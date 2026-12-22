//! The wallpaper pictures a host collects from the computers connected to
//! it: whom to ask when, and which ones to keep (research R16.1, data-model
//! E11). Rules only; the service does the asking and tells the frontends.
//!
//! Pictures are private: they stay in memory, and only a host with a
//! frontend to show them asks for any.

use std::{
    collections::{BTreeMap, HashMap},
    net::SocketAddr,
};

use roamkey_ipc::{picture::Picture, thumb::Thumb};

use crate::file_transfer::WallpaperAnswer;

/// How often a computer is asked whether its wallpaper changed. Usually the
/// colour blocks in its advertisement tell sooner; also the pause after a
/// failure.
const REFRESH_MS: u64 = 30_000;

/// A computer this host has a connection entry for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Peer {
    /// Normalized certificate fingerprint.
    pub(crate) fingerprint: String,
    /// The established session, if there is one and the other side answers
    /// wallpaper requests (`CAP_WALLPAPER_V1`).
    pub(crate) link: Option<Link>,
    /// The colour blocks it advertises.
    pub(crate) thumb: Option<Thumb>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Link {
    /// Differs for every session.
    pub(crate) session: u64,
    pub(crate) addr: SocketAddr,
}

/// Request the wallpaper of a computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ask {
    pub(crate) fingerprint: String,
    pub(crate) addr: SocketAddr,
    /// [`Picture::id`] at hand, 0 for none.
    pub(crate) known: u64,
}

/// What to do now.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) ask: Vec<Ask>,
    /// Computers whose picture was dropped.
    pub(crate) dropped: Vec<String>,
}

/// What an answer changed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// Nothing to show differently.
    Same,
    /// The picture to show from now on; `None` for none.
    Changed(Option<Picture>),
    /// The first failure in a row: worth a log line.
    Failed,
}

#[derive(Debug, Default)]
struct Entry {
    picture: Option<Picture>,
    /// The last request, unless a new one is due anyway.
    asked: Option<Asked>,
    failing: bool,
}

/// When a computer was last asked, and what was known of it then.
#[derive(Debug)]
struct Asked {
    at: u64,
    session: u64,
    thumb: Option<Thumb>,
}

#[derive(Debug, Default)]
pub(crate) struct Pictures {
    entries: BTreeMap<String, Entry>,
    /// Requests under way, at most one per computer; `false` once the
    /// answer is no longer wanted.
    in_flight: HashMap<String, bool>,
}

impl Pictures {
    /// `now` in monotonic milliseconds. `watched`: a frontend is connected.
    /// `peers`: every computer this one has a connection entry for,
    /// connected or not; the picture of an offline one is kept. One listed
    /// more than once (several connections) is asked over one of them.
    pub(crate) fn plan(&mut self, now: u64, host: bool, watched: bool, peers: &[Peer]) -> Plan {
        let mut plan = Plan::default();
        let peers = if host { peers } else { &[] };
        let listed = |fingerprint: &str| peers.iter().any(|p| p.fingerprint == fingerprint);
        self.entries.retain(|fingerprint, entry| {
            let keep = listed(fingerprint);
            if !keep && entry.picture.is_some() {
                plan.dropped.push(fingerprint.clone());
            }
            keep
        });
        for (fingerprint, wanted) in &mut self.in_flight {
            *wanted &= listed(fingerprint);
        }
        if !watched {
            return plan;
        }
        for (peer, link) in self.reachable(peers) {
            if self.in_flight.contains_key(&peer.fingerprint) {
                continue;
            }
            let entry = self.entries.entry(peer.fingerprint.clone()).or_default();
            let settled = entry.asked.as_ref().is_some_and(|asked| {
                asked.session == link.session
                    && asked.thumb == peer.thumb
                    && now.saturating_sub(asked.at) < REFRESH_MS
            });
            if settled {
                continue;
            }
            entry.asked = Some(Asked {
                at: now,
                session: link.session,
                thumb: peer.thumb.clone(),
            });
            self.in_flight.insert(peer.fingerprint.clone(), true);
            plan.ask.push(Ask {
                fingerprint: peer.fingerprint.clone(),
                addr: link.addr,
                known: entry.picture.as_ref().map_or(0, Picture::id),
            });
        }
        plan
    }

    /// Each connected computer once, in the order of their fingerprints:
    /// over the session last asked while that exists, else over the oldest.
    fn reachable<'a>(&self, peers: &'a [Peer]) -> Vec<(&'a Peer, Link)> {
        let mut chosen: BTreeMap<&str, (&Peer, Link)> = BTreeMap::new();
        for peer in peers {
            let Some(link) = peer.link else { continue };
            let asked = self.entries.get(&peer.fingerprint);
            let asked = asked.and_then(|e| Some(e.asked.as_ref()?.session));
            let rank = |link: Link| (Some(link.session) != asked, link.session);
            let best = chosen.entry(&peer.fingerprint).or_insert((peer, link));
            if rank(link) < rank(best.1) {
                *best = (peer, link);
            }
        }
        chosen.into_values().collect()
    }

    /// A frontend connected: ask everyone again in the next [`Self::plan`].
    pub(crate) fn frontend_joined(&mut self) {
        for entry in self.entries.values_mut() {
            entry.asked = None;
        }
    }

    /// The request to `fingerprint` ended; `None` means it failed. Call
    /// [`Self::plan`] first, so an answer that is no longer wanted is
    /// recognized. After a failure the old picture stays.
    pub(crate) fn answered(
        &mut self,
        fingerprint: &str,
        answer: Option<WallpaperAnswer>,
    ) -> Outcome {
        let wanted = self.in_flight.remove(fingerprint).unwrap_or(false);
        let Some(entry) = self.entries.get_mut(fingerprint).filter(|_| wanted) else {
            return Outcome::Same;
        };
        let picture = match answer {
            None => {
                return if std::mem::replace(&mut entry.failing, true) {
                    Outcome::Same
                } else {
                    Outcome::Failed
                };
            }
            Some(WallpaperAnswer::Unchanged) => entry.picture.clone(),
            Some(WallpaperAnswer::NoWallpaper) => None,
            Some(WallpaperAnswer::Picture(picture)) => Some(picture),
        };
        entry.failing = false;
        if picture == entry.picture {
            return Outcome::Same;
        }
        entry.picture.clone_from(&picture);
        Outcome::Changed(picture)
    }

    /// Every picture at hand, by fingerprint.
    pub(crate) fn held(&self) -> impl Iterator<Item = (&str, &Picture)> {
        self.entries.iter().filter_map(|(fingerprint, entry)| {
            Some((fingerprint.as_str(), entry.picture.as_ref()?))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST: bool = true;
    const WATCHED: bool = true;

    fn picture(n: u8) -> Picture {
        Picture::new(vec![0xff, 0xd8, 0xff, n]).unwrap()
    }

    fn thumb(n: u8) -> Option<Thumb> {
        Some(Thumb::new([n; 120]))
    }

    fn peer(name: &str, session: u64) -> Peer {
        Peer {
            fingerprint: name.to_owned(),
            link: Some(Link {
                session,
                addr: "192.0.2.7:4252".parse().unwrap(),
            }),
            thumb: thumb(1),
        }
    }

    fn offline(name: &str) -> Peer {
        Peer {
            link: None,
            ..peer(name, 0)
        }
    }

    fn asked(plan: &Plan) -> Vec<(&str, u64)> {
        plan.ask
            .iter()
            .map(|a| (a.fingerprint.as_str(), a.known))
            .collect()
    }

    /// Pictures with `a` connected and its picture 1 received at time 0.
    fn with_a() -> Pictures {
        let mut p = Pictures::default();
        let plan = p.plan(0, HOST, WATCHED, &[peer("a", 1)]);
        assert_eq!(asked(&plan), [("a", 0)]);
        assert_eq!(
            p.answered("a", Some(WallpaperAnswer::Picture(picture(1)))),
            Outcome::Changed(Some(picture(1)))
        );
        p
    }

    fn held(p: &Pictures) -> Vec<(&str, u64)> {
        p.held().map(|(fp, picture)| (fp, picture.id())).collect()
    }

    #[test]
    fn asks_once_on_connecting_then_every_30_seconds_with_the_number_at_hand() {
        let mut p = with_a();
        let peers = [peer("a", 1)];
        for now in [1, 500, 29_999] {
            assert_eq!(p.plan(now, HOST, WATCHED, &peers), Plan::default());
        }
        let plan = p.plan(30_000, HOST, WATCHED, &peers);
        assert_eq!(asked(&plan), [("a", picture(1).id())]);
        assert_eq!(plan.ask[0].addr, peers[0].link.unwrap().addr);
        let outcome = p.answered("a", Some(WallpaperAnswer::Unchanged));
        assert_eq!(outcome, Outcome::Same);
        assert_eq!(held(&p), [("a", picture(1).id())]);
    }

    #[test]
    fn asks_only_as_host_with_a_frontend_and_a_capable_connected_peer() {
        let mut p = Pictures::default();
        let peers = [peer("a", 1), offline("b")];
        assert_eq!(p.plan(0, false, WATCHED, &peers), Plan::default());
        assert_eq!(p.plan(0, HOST, false, &peers), Plan::default());
        assert_eq!(asked(&p.plan(0, HOST, WATCHED, &peers)), [("a", 0)]);
    }

    #[test]
    fn changed_colours_and_a_new_session_and_a_new_frontend_ask_at_once() {
        let mut p = with_a();
        let known = picture(1).id();
        let changed = Peer {
            thumb: thumb(2),
            ..peer("a", 1)
        };
        let plan = p.plan(1_000, HOST, WATCHED, std::slice::from_ref(&changed));
        assert_eq!(asked(&plan), [("a", known)]);
        p.answered("a", Some(WallpaperAnswer::Unchanged));

        let reconnected = Peer {
            thumb: thumb(2),
            ..peer("a", 2)
        };
        let peers = [reconnected];
        let plan = p.plan(2_000, HOST, WATCHED, &peers);
        assert_eq!(asked(&plan), [("a", known)]);
        p.answered("a", Some(WallpaperAnswer::Unchanged));

        assert!(p.plan(2_500, HOST, WATCHED, &peers).ask.is_empty());
        p.frontend_joined();
        let plan = p.plan(3_000, HOST, WATCHED, &peers);
        assert_eq!(asked(&plan), [("a", known)]);
    }

    #[test]
    fn a_computer_with_two_connections_is_asked_over_one_of_them() {
        let link = |session: u64| {
            let mut peer = peer("a", session);
            let port = 4000 + session as u16;
            peer.link.as_mut().unwrap().addr.set_port(port);
            peer
        };
        let ports = |plan: &Plan| -> Vec<u16> { plan.ask.iter().map(|a| a.addr.port()).collect() };
        // An offline entry of the same computer does not hide the others.
        let one_way = [offline("a"), link(1), link(2)];
        let other_way = [link(2), link(1), offline("a")];
        for first in [&one_way, &other_way] {
            let mut p = Pictures::default();
            assert_eq!(ports(&p.plan(0, HOST, WATCHED, first)), [4001]);
            p.answered("a", Some(WallpaperAnswer::Picture(picture(1))));
            for now in (500..30_000).step_by(500) {
                let peers = if now % 1_000 == 0 {
                    &one_way
                } else {
                    &other_way
                };
                assert_eq!(p.plan(now, HOST, WATCHED, peers), Plan::default());
            }
            let plan = p.plan(30_000, HOST, WATCHED, &other_way);
            assert_eq!(ports(&plan), [4001]);
            p.answered("a", Some(WallpaperAnswer::Unchanged));

            // The one in use ends: over the other, at once and once.
            let left = [offline("a"), link(2)];
            let plan = p.plan(30_500, HOST, WATCHED, &left);
            assert_eq!(ports(&plan), [4002]);
            p.answered("a", Some(WallpaperAnswer::Unchanged));
            // It stays with that one, also next to an older session.
            for peers in [&left[..], &one_way, &other_way] {
                assert_eq!(p.plan(31_000, HOST, WATCHED, peers), Plan::default());
            }
            assert_eq!(held(&p), [("a", picture(1).id())]);
        }
    }

    #[test]
    fn one_request_at_a_time_and_a_change_meanwhile_is_not_lost() {
        let mut p = Pictures::default();
        let first = [peer("a", 1), peer("b", 2)];
        let plan = p.plan(0, HOST, WATCHED, &first);
        assert_eq!(asked(&plan), [("a", 0), ("b", 0)]);
        let changed = [Peer {
            thumb: thumb(9),
            ..peer("a", 1)
        }];
        // `b` is gone, `a` changed: no second request while one is under way.
        assert!(p.plan(60_000, HOST, WATCHED, &changed).ask.is_empty());
        p.answered("a", Some(WallpaperAnswer::Picture(picture(1))));
        let plan = p.plan(60_001, HOST, WATCHED, &changed);
        assert_eq!(asked(&plan), [("a", picture(1).id())]);
    }

    #[test]
    fn pictures_go_with_the_computer_and_with_the_role_but_stay_while_offline() {
        let mut p = with_a();
        // Offline, and no frontend: kept.
        assert_eq!(p.plan(1, HOST, false, &[offline("a")]), Plan::default());
        assert_eq!(held(&p).len(), 1);
        // Removed.
        let plan = p.plan(2, HOST, WATCHED, &[]);
        assert_eq!(plan.dropped, ["a"]);
        assert!(held(&p).is_empty());
        // Said once.
        assert_eq!(p.plan(3, HOST, WATCHED, &[]), Plan::default());

        // No longer the host, although the connection still exists.
        let mut p = with_a();
        let plan = p.plan(1, false, WATCHED, &[peer("a", 1)]);
        assert_eq!((plan.dropped.len(), plan.ask.len()), (1, 0));
        assert!(held(&p).is_empty());

        // Its wallpaper is gone.
        let mut p = with_a();
        p.plan(30_000, HOST, WATCHED, &[peer("a", 1)]);
        assert_eq!(
            p.answered("a", Some(WallpaperAnswer::NoWallpaper)),
            Outcome::Changed(None)
        );
        assert!(held(&p).is_empty());
    }

    #[test]
    fn a_late_answer_from_a_removed_computer_is_ignored() {
        let mut p = Pictures::default();
        let peers = [peer("a", 1)];
        p.plan(0, HOST, WATCHED, &peers);
        p.plan(1, HOST, WATCHED, &[]);
        // Back before the answer: still the old request, still unwanted,
        // and no second one next to it.
        assert!(p.plan(2, HOST, WATCHED, &peers).ask.is_empty());
        let late = Some(WallpaperAnswer::Picture(picture(1)));
        assert_eq!(p.answered("a", late.clone()), Outcome::Same);
        assert!(held(&p).is_empty());
        assert_eq!(asked(&p.plan(3, HOST, WATCHED, &peers)), [("a", 0)]);

        // Not the host any more when it arrives.
        p.plan(4, false, WATCHED, &peers);
        assert_eq!(p.answered("a", late.clone()), Outcome::Same);
        assert!(held(&p).is_empty());
        // Never asked for.
        assert_eq!(p.answered("z", late), Outcome::Same);
    }

    #[test]
    fn failures_keep_the_picture_retry_after_30_seconds_and_are_reported_once() {
        let mut p = with_a();
        let peers = [peer("a", 1)];
        assert_eq!(p.plan(30_000, HOST, WATCHED, &peers).ask.len(), 1);
        assert_eq!(p.answered("a", None), Outcome::Failed);
        assert_eq!(held(&p).len(), 1);
        assert!(p.plan(59_999, HOST, WATCHED, &peers).ask.is_empty());
        assert_eq!(p.plan(60_000, HOST, WATCHED, &peers).ask.len(), 1);
        assert_eq!(p.answered("a", None), Outcome::Same);
        // It works again, then fails anew: reported again.
        p.plan(90_000, HOST, WATCHED, &peers);
        p.answered("a", Some(WallpaperAnswer::Unchanged));
        p.plan(120_000, HOST, WATCHED, &peers);
        assert_eq!(p.answered("a", None), Outcome::Failed);
    }
}
