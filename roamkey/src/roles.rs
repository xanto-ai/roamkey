//! Whether a standby or member computer should join a host it sees on
//! the network (research R06). Pure decision logic: the caller supplies
//! everything, including the current time.
//!
//! The rule table, evaluated top to bottom:
//!
//! | this computer            | hosts it sees            | result                              |
//! | ------------------------ | ------------------------ | ----------------------------------- |
//! | is a host                | any                      | nothing (hosts never join hosts)    |
//! | disconnected (suspended) | any                      | nothing; offer "reconnect" when its own host is there |
//! | belongs to a host        | that host                | nothing to do; it is the owner      |
//! | belongs to a host        | a stranger               | ask whether to switch               |
//! | belongs to nobody        | exactly one              | join it (ask first if configured)   |
//! | belongs to nobody        | two or more              | let the user choose                 |
//!
//! "Exactly one" also requires that it is the only host seen during this
//! run ([`JoinContext::hosts_seen`]); after two or more, the one left is
//! asked about like with confirmation on.
//!
//! Decisions involving a host this computer does not already trust are
//! held back for [`OBSERVATION_MS`] after the first such host appeared,
//! so two computers becoming hosts at almost the same time are both
//! seen before anything is decided.
//!
//! The only verdict that grants control without asking is
//! [`Verdict::AutoJoin`]; every rule that could be in doubt resolves to
//! asking or to doing nothing.
//!
//! Feature 003 adds two rules on top, kept apart from the automatic join
//! above and never reading [`JoinContext::hosts_seen`] (contracts section
//! 6): following a new host after a hand-over ([`follow_transfer`], S08;
//! [`follow_offline`], S09), which may also grant control without asking
//! ([`Follow::Join`]), and leaving out a host that removed this computer
//! in its current discovery round (S10, applied by [`decide_join`]).

use std::collections::{BTreeMap, BTreeSet};

use roamkey_ipc::{JoinPrompt, Role};

/// Monotonic milliseconds supplied by the caller.
pub type Millis = u64;

/// How long to watch after the first untrusted host appears before
/// deciding anything about it.
pub const OBSERVATION_MS: Millis = 3_000;

/// How many distinct hosts a computer remembers per run (see [`JoinContext::hosts_seen`]); beyond that it simply
/// counts as having seen several.
pub const MAX_REMEMBERED_HOSTS: usize = 32;

/// A host currently advertising itself on the network. Fingerprints
/// must already be normalized
/// ([`roamkey_ipc::group::normalize_fingerprint`]); this computer's own
/// advertisement must not be included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostSighting {
    pub fingerprint: String,
    /// When this computer started advertising the host role (resets
    /// when it disappears or stops being a host).
    pub host_since: Millis,
}

/// Everything [`decide_join`] looks at.
#[derive(Debug, Clone)]
pub struct JoinContext<'a> {
    pub role: Role,
    /// The user pressed "disconnect" and has not acted since.
    pub suspended: bool,
    /// "Ask before joining a host".
    pub require_confirm: bool,
    /// The host this computer belongs to (normalized fingerprint).
    pub owner: Option<&'a str>,
    /// Whether `owner` is currently in the authorized list.
    pub owner_authorized: bool,
    /// Authorized fingerprints from a configuration written before
    /// owners existed. Only consulted while `owner` is `None`; any
    /// entry makes the computer count as belonging to a host.
    pub legacy_trusted: &'a BTreeSet<String>,
    /// Hosts the user declined during this run.
    pub declined: &'a BTreeSet<String>,
    /// How many different hosts this computer has seen during this run,
    /// in whatever state it was in at the time (it may have been a host
    /// itself, or trusted a legacy entry), including those in `hosts`
    /// (saturating at [`MAX_REMEMBERED_HOSTS`]). Advertisements are unauthenticated:
    /// a forged withdrawal or role change can make a host vanish from
    /// `hosts`, so once two have been seen no host is joined without
    /// asking, even if only one is left.
    pub hosts_seen: usize,
    pub hosts: &'a [HostSighting],
    pub now: Millis,
    /// What `owner` currently advertises when it is on the network (any
    /// role), for S09.
    pub owner_advert: Option<OwnerAdvert<'a>>,
    /// Fingerprints in the arrangement saved on this computer (normalized).
    pub arrangement_members: &'a BTreeSet<String>,
    /// Discovery round (`r`) each host in `hosts` advertises; a host
    /// missing here advertises none, which is never a new round.
    pub host_rounds: &'a BTreeMap<String, u32>,
    /// Hosts that removed this computer, with their round at the time
    /// (data-model E04).
    pub declined_rounds: &'a BTreeMap<String, u32>,
}

/// Role and owner advertised by the host this computer belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerAdvert<'a> {
    pub role: Role,
    pub owner: Option<&'a str>,
}

/// Whether to follow the host this computer belongs to over to a new
/// host (S08, S09).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Follow {
    /// The rule does not apply; the 002 rules decide.
    No,
    /// Belong to this host from now on, without asking.
    Join { fingerprint: String },
    /// "Ask before joining a host" is on: ask about this host.
    Ask { fingerprint: String },
}

/// What to do about the hosts in view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Nothing to do and nothing to ask.
    Idle,
    /// Still within the observation window; decide again at `until`.
    Wait { until: Millis },
    /// Join this host without asking.
    AutoJoin { fingerprint: String },
    /// Ask the user.
    Prompt(JoinPrompt),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinDecision {
    /// A trusted host (the owner, or a legacy authorized computer) that
    /// is currently advertising the host role and may control this
    /// computer. Its authorization already exists; nothing is granted.
    pub owner_host: Option<String>,
    pub verdict: Verdict,
}

impl JoinDecision {
    fn idle() -> Self {
        Self {
            owner_host: None,
            verdict: Verdict::Idle,
        }
    }
}

/// S10: `host` removed this computer and has not started a discovery
/// round since, so it is no candidate at all (neither joined nor asked
/// about).
pub fn removed_this_round(ctx: &JoinContext<'_>, host: &str) -> bool {
    ctx.declined_rounds
        .get(host)
        .is_some_and(|round| !newer_round(ctx.host_rounds.get(host).copied(), *round))
}

/// Whether a host advertising round `seen` started a new one since
/// `recorded`. An older round is an advertisement from before the removal.
/// Rounds wrap, so they compare like serial numbers.
pub fn newer_round(seen: Option<u32>, recorded: u32) -> bool {
    seen.is_some_and(|seen| (1..=u32::MAX / 2).contains(&seen.wrapping_sub(recorded)))
}

/// S08: the owner `from` told this computer (over its own session) that
/// `new_host` is the host now. Followed when `from` is the owner, the new
/// host is in the saved arrangement and the user has not disconnected;
/// asked about instead when "ask before joining" is on. An earlier removal
/// by the new host (S10) does not matter: it takes over a group this
/// computer is part of, and its new round may not have been seen yet.
pub fn follow_transfer(ctx: &JoinContext<'_>, from: &str, new_host: &str) -> Follow {
    if ctx.owner != Some(from) {
        return Follow::No;
    }
    follow_to(ctx, new_host)
}

/// S09: back after missing the hand-over, the owner advertises "member of
/// B" while B advertises the host role. Followed under the same conditions
/// as [`follow_transfer`].
pub fn follow_offline(ctx: &JoinContext<'_>) -> Follow {
    let Some(OwnerAdvert {
        role: Role::Member,
        owner: Some(new_host),
    }) = ctx.owner_advert
    else {
        return Follow::No;
    };
    if !ctx.hosts.iter().any(|h| h.fingerprint == new_host) || removed_this_round(ctx, new_host) {
        return Follow::No;
    }
    follow_to(ctx, new_host)
}

fn follow_to(ctx: &JoinContext<'_>, new_host: &str) -> Follow {
    let Some(owner) = ctx.owner else {
        return Follow::No;
    };
    if ctx.role == Role::Host
        || ctx.suspended
        || new_host == owner
        || !ctx.arrangement_members.contains(new_host)
    {
        return Follow::No;
    }
    let fingerprint = new_host.to_owned();
    if ctx.require_confirm {
        Follow::Ask { fingerprint }
    } else {
        Follow::Join { fingerprint }
    }
}

/// Apply the rule table in the module docs.
pub fn decide_join(ctx: &JoinContext<'_>) -> JoinDecision {
    if ctx.role == Role::Host {
        return JoinDecision::idle();
    }
    // S10: a host that removed this computer in its current round is not
    // considered at all.
    let candidates: Vec<HostSighting> = ctx
        .hosts
        .iter()
        .filter(|h| !removed_this_round(ctx, &h.fingerprint))
        .cloned()
        .collect();
    let ctx = &JoinContext {
        hosts: &candidates,
        ..ctx.clone()
    };
    let present = |fp: &str| ctx.hosts.iter().any(|h| h.fingerprint == fp);

    if ctx.suspended {
        // Only a local action may restore the connection; the prompt is
        // offered when the host the user disconnected from is around.
        let verdict = match ctx.owner {
            Some(owner) if present(owner) => Verdict::Prompt(JoinPrompt::Reconnect {
                fingerprint: owner.to_owned(),
            }),
            _ => Verdict::Idle,
        };
        return JoinDecision {
            owner_host: None,
            verdict,
        };
    }

    let trusted: BTreeSet<&str> = match ctx.owner {
        Some(owner) => BTreeSet::from([owner]),
        None => ctx.legacy_trusted.iter().map(String::as_str).collect(),
    };

    if !trusted.is_empty() {
        let mut owner_host = None;
        let mut reconnect = None;
        match ctx.owner {
            Some(owner) if present(owner) => {
                if ctx.owner_authorized {
                    owner_host = Some(owner.to_owned());
                } else {
                    // The authorization was removed elsewhere (e.g. in the
                    // settings); restoring it needs the user's consent.
                    reconnect = Some(owner.to_owned());
                }
            }
            Some(_) => {}
            None => {
                owner_host = trusted
                    .iter()
                    .find(|fp| present(fp))
                    .map(|fp| fp.to_string());
            }
        }
        let strangers: Vec<&HostSighting> = ctx
            .hosts
            .iter()
            .filter(|h| !trusted.contains(h.fingerprint.as_str()))
            .collect();
        let verdict = if let Some(fingerprint) = reconnect {
            Verdict::Prompt(JoinPrompt::Reconnect { fingerprint })
        } else {
            stranger_verdict(ctx, &strangers)
        };
        return JoinDecision {
            owner_host,
            verdict,
        };
    }

    // Belongs to nobody.
    let hosts: Vec<&HostSighting> = ctx.hosts.iter().collect();
    let Some(until) = observation_end(&hosts) else {
        return JoinDecision::idle();
    };
    // Seen more than one host this run: the one left may only be there
    // because the others were made to look gone, so ask.
    let seen_several = ctx.hosts_seen.max(hosts.len()) > 1;
    let verdict = if ctx.now < until {
        Verdict::Wait { until }
    } else {
        match hosts.as_slice() {
            [only] if ctx.declined.contains(&only.fingerprint) => Verdict::Idle,
            [only] if ctx.require_confirm || seen_several => Verdict::Prompt(JoinPrompt::Confirm {
                fingerprint: only.fingerprint.clone(),
                handed_over: false,
            }),
            [only] => Verdict::AutoJoin {
                fingerprint: only.fingerprint.clone(),
            },
            // Two or more: declining one never turns the rest into an
            // automatic join; the user still chooses.
            several
                if several
                    .iter()
                    .any(|h| !ctx.declined.contains(&h.fingerprint)) =>
            {
                Verdict::Prompt(JoinPrompt::Choose)
            }
            _ => Verdict::Idle,
        }
    };
    JoinDecision {
        owner_host: None,
        verdict,
    }
}

/// A computer that already belongs to a host never joins a stranger on
/// its own; it can only be asked.
fn stranger_verdict(ctx: &JoinContext<'_>, strangers: &[&HostSighting]) -> Verdict {
    let Some(until) = observation_end(strangers) else {
        return Verdict::Idle;
    };
    if ctx.now < until {
        return Verdict::Wait { until };
    }
    let undeclined: Vec<&&HostSighting> = strangers
        .iter()
        .filter(|h| !ctx.declined.contains(&h.fingerprint))
        .collect();
    match undeclined.as_slice() {
        [] => Verdict::Idle,
        [one] => Verdict::Prompt(JoinPrompt::Confirm {
            fingerprint: one.fingerprint.clone(),
            handed_over: false,
        }),
        _ => Verdict::Prompt(JoinPrompt::Choose),
    }
}

/// End of the observation window, anchored at the earliest of `hosts`
/// to start advertising the host role.
fn observation_end(hosts: &[&HostSighting]) -> Option<Millis> {
    hosts
        .iter()
        .map(|h| h.host_since)
        .min()
        .map(|since| since.saturating_add(OBSERVATION_MS))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "sample-host-a";
    const B: &str = "sample-host-b";
    const X: &str = "sample-host-x";
    const LATER: Millis = 10_000;

    fn seen(fp: &str, since: Millis) -> HostSighting {
        HostSighting {
            fingerprint: fp.into(),
            host_since: since,
        }
    }

    struct Case {
        role: Role,
        suspended: bool,
        require_confirm: bool,
        owner: Option<&'static str>,
        owner_authorized: bool,
        legacy: BTreeSet<String>,
        declined: BTreeSet<String>,
        hosts_seen: usize,
        hosts: Vec<HostSighting>,
        now: Millis,
        owner_advert: Option<(Role, Option<&'static str>)>,
        members: BTreeSet<String>,
        rounds: BTreeMap<String, u32>,
        declined_rounds: BTreeMap<String, u32>,
    }

    impl Default for Case {
        fn default() -> Self {
            Self {
                role: Role::Standby,
                suspended: false,
                require_confirm: false,
                owner: None,
                owner_authorized: true,
                legacy: BTreeSet::new(),
                declined: BTreeSet::new(),
                hosts_seen: 0,
                hosts: Vec::new(),
                now: LATER,
                owner_advert: None,
                members: BTreeSet::new(),
                rounds: BTreeMap::new(),
                declined_rounds: BTreeMap::new(),
            }
        }
    }

    impl Case {
        fn with_ctx<T>(&self, f: impl FnOnce(&JoinContext<'_>) -> T) -> T {
            f(&JoinContext {
                role: self.role,
                suspended: self.suspended,
                require_confirm: self.require_confirm,
                owner: self.owner,
                owner_authorized: self.owner_authorized,
                legacy_trusted: &self.legacy,
                declined: &self.declined,
                hosts_seen: self.hosts_seen,
                hosts: &self.hosts,
                now: self.now,
                owner_advert: self
                    .owner_advert
                    .map(|(role, owner)| OwnerAdvert { role, owner }),
                arrangement_members: &self.members,
                host_rounds: &self.rounds,
                declined_rounds: &self.declined_rounds,
            })
        }

        fn decide(&self) -> JoinDecision {
            self.with_ctx(decide_join)
        }

        fn transfer(&self, from: &str, new_host: &str) -> Follow {
            self.with_ctx(|ctx| follow_transfer(ctx, from, new_host))
        }

        fn offline(&self) -> Follow {
            self.with_ctx(follow_offline)
        }
    }

    fn is_auto_join(decision: &JoinDecision) -> bool {
        matches!(decision.verdict, Verdict::AutoJoin { .. })
    }

    // --- R06 row 1: disconnected -------------------------------------

    #[test]
    fn suspended_never_joins_anyone() {
        for owner in [None, Some(A)] {
            for hosts in [
                vec![seen(X, 0)],
                vec![seen(A, 0)],
                vec![seen(A, 0), seen(X, 0)],
            ] {
                let d = Case {
                    suspended: true,
                    owner,
                    hosts,
                    ..Case::default()
                }
                .decide();
                assert!(!is_auto_join(&d), "{d:?}");
                assert_eq!(d.owner_host, None, "suspended must not count as joined");
                assert!(!matches!(
                    d.verdict,
                    Verdict::Prompt(JoinPrompt::Confirm { .. } | JoinPrompt::Choose)
                ));
            }
        }
    }

    #[test]
    fn suspended_offers_reconnect_only_for_its_own_host() {
        let d = Case {
            suspended: true,
            owner: Some(A),
            hosts: vec![seen(A, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(
            d.verdict,
            Verdict::Prompt(JoinPrompt::Reconnect {
                fingerprint: A.into()
            })
        );
        let d = Case {
            suspended: true,
            owner: Some(A),
            hosts: vec![seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Idle);
    }

    // --- R06 row 2: belongs to a host, sees that host ----------------

    #[test]
    fn owner_host_needs_no_action_and_no_wait() {
        for require_confirm in [false, true] {
            let d = Case {
                owner: Some(A),
                require_confirm,
                hosts: vec![seen(A, LATER)],
                ..Case::default()
            }
            .decide();
            assert_eq!(d.owner_host.as_deref(), Some(A));
            assert_eq!(d.verdict, Verdict::Idle);
        }
    }

    #[test]
    fn owner_without_authorization_asks_to_reconnect() {
        let d = Case {
            owner: Some(A),
            owner_authorized: false,
            hosts: vec![seen(A, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.owner_host, None);
        assert_eq!(
            d.verdict,
            Verdict::Prompt(JoinPrompt::Reconnect {
                fingerprint: A.into()
            })
        );
    }

    #[test]
    fn legacy_authorization_counts_as_belonging() {
        let legacy = BTreeSet::from([A.to_string()]);
        let d = Case {
            legacy: legacy.clone(),
            hosts: vec![seen(A, LATER)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.owner_host.as_deref(), Some(A));
        assert_eq!(d.verdict, Verdict::Idle);

        // A stranger is a stranger even without a recorded owner.
        let d = Case {
            legacy,
            hosts: vec![seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert!(!is_auto_join(&d));
        assert_eq!(
            d.verdict,
            Verdict::Prompt(JoinPrompt::Confirm {
                fingerprint: X.into(),
                handed_over: false
            })
        );
    }

    #[test]
    fn legacy_list_is_ignored_once_an_owner_is_recorded() {
        let d = Case {
            owner: Some(A),
            legacy: BTreeSet::from([A.to_string(), B.to_string()]),
            hosts: vec![seen(B, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.owner_host, None);
        assert_eq!(
            d.verdict,
            Verdict::Prompt(JoinPrompt::Confirm {
                fingerprint: B.into(),
                handed_over: false
            })
        );
    }

    // --- R06 row 3: belongs to a host, sees a stranger ---------------

    #[test]
    fn stranger_is_asked_about_never_joined() {
        for require_confirm in [false, true] {
            for hosts in [vec![seen(X, 0)], vec![seen(A, 0), seen(X, 0)]] {
                let d = Case {
                    role: Role::Member,
                    owner: Some(A),
                    require_confirm,
                    hosts,
                    ..Case::default()
                }
                .decide();
                assert!(!is_auto_join(&d), "{d:?}");
                assert_eq!(
                    d.verdict,
                    Verdict::Prompt(JoinPrompt::Confirm {
                        fingerprint: X.into(),
                        handed_over: false
                    })
                );
            }
        }
    }

    #[test]
    fn declined_stranger_is_not_asked_again() {
        let d = Case {
            owner: Some(A),
            declined: BTreeSet::from([X.to_string()]),
            hosts: vec![seen(A, 0), seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.owner_host.as_deref(), Some(A));
        assert_eq!(d.verdict, Verdict::Idle);
    }

    #[test]
    fn several_strangers_ask_to_choose() {
        let d = Case {
            owner: Some(A),
            hosts: vec![seen(B, 0), seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Prompt(JoinPrompt::Choose));
    }

    // --- R06 row 4: belongs to nobody, exactly one host --------------

    #[test]
    fn single_host_is_joined_automatically() {
        let d = Case {
            hosts: vec![seen(A, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(
            d.verdict,
            Verdict::AutoJoin {
                fingerprint: A.into()
            }
        );
        assert_eq!(d.owner_host, None);
    }

    #[test]
    fn single_host_with_confirmation_on_is_asked_about() {
        let d = Case {
            require_confirm: true,
            hosts: vec![seen(A, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(
            d.verdict,
            Verdict::Prompt(JoinPrompt::Confirm {
                fingerprint: A.into(),
                handed_over: false
            })
        );
    }

    #[test]
    fn declined_single_host_is_left_alone() {
        let d = Case {
            declined: BTreeSet::from([A.to_string()]),
            hosts: vec![seen(A, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Idle);
    }

    // --- R06 row 5: belongs to nobody, two or more hosts -------------

    #[test]
    fn several_hosts_ask_to_choose_and_never_join() {
        for require_confirm in [false, true] {
            let d = Case {
                require_confirm,
                hosts: vec![seen(A, 0), seen(X, 1_000)],
                ..Case::default()
            }
            .decide();
            assert_eq!(d.verdict, Verdict::Prompt(JoinPrompt::Choose));
        }
    }

    #[test]
    fn declining_one_of_two_hosts_does_not_join_the_other() {
        let d = Case {
            declined: BTreeSet::from([X.to_string()]),
            hosts: vec![seen(A, 0), seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert!(!is_auto_join(&d));
        assert_eq!(d.verdict, Verdict::Prompt(JoinPrompt::Choose));

        let d = Case {
            declined: BTreeSet::from([A.to_string(), X.to_string()]),
            hosts: vec![seen(A, 0), seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Idle);
    }

    #[test]
    fn no_hosts_no_action() {
        assert_eq!(Case::default().decide(), JoinDecision::idle());
        let d = Case {
            owner: Some(A),
            ..Case::default()
        }
        .decide();
        assert_eq!(d, JoinDecision::idle());
    }

    // --- hosts seen earlier in this run -----------------------------

    #[test]
    fn single_host_after_several_were_seen_is_asked_about() {
        for hosts_seen in [2, MAX_REMEMBERED_HOSTS] {
            let d = Case {
                hosts_seen,
                hosts: vec![seen(A, 0)],
                ..Case::default()
            }
            .decide();
            assert_eq!(
                d.verdict,
                Verdict::Prompt(JoinPrompt::Confirm {
                    fingerprint: A.into(),
                    handed_over: false
                })
            );
        }
        // Several present still means choosing; a declined one is left
        // alone as before.
        let d = Case {
            hosts_seen: 3,
            hosts: vec![seen(A, 0), seen(X, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Prompt(JoinPrompt::Choose));
        let d = Case {
            hosts_seen: 2,
            declined: BTreeSet::from([A.to_string()]),
            hosts: vec![seen(A, 0)],
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Idle);
    }

    #[test]
    fn only_host_ever_seen_is_still_joined_automatically() {
        // `hosts_seen` may lag behind `hosts`; one is one either way.
        for hosts_seen in [0, 1] {
            let d = Case {
                hosts_seen,
                hosts: vec![seen(A, 0)],
                ..Case::default()
            }
            .decide();
            assert!(is_auto_join(&d), "{d:?}");
        }
    }

    // --- observation window -----------------------------------------

    #[test]
    fn nothing_is_decided_during_observation() {
        let hosts = vec![seen(A, 1_000)];
        for now in [1_000, 2_000, 3_999] {
            let d = Case {
                hosts: hosts.clone(),
                now,
                ..Case::default()
            }
            .decide();
            assert_eq!(d.verdict, Verdict::Wait { until: 4_000 }, "at {now}");
        }
        let d = Case {
            hosts,
            now: 4_000,
            ..Case::default()
        }
        .decide();
        assert!(is_auto_join(&d));
    }

    #[test]
    fn second_host_within_observation_prevents_auto_join() {
        // Two computers became hosts almost at once.
        let d = Case {
            hosts: vec![seen(A, 1_000), seen(X, 3_900)],
            now: 4_000,
            ..Case::default()
        }
        .decide();
        assert_eq!(d.verdict, Verdict::Prompt(JoinPrompt::Choose));
    }

    #[test]
    fn stranger_prompt_also_waits_for_observation() {
        let d = Case {
            owner: Some(A),
            hosts: vec![seen(A, 0), seen(X, 9_000)],
            now: 10_000,
            ..Case::default()
        }
        .decide();
        assert_eq!(d.owner_host.as_deref(), Some(A));
        assert_eq!(d.verdict, Verdict::Wait { until: 12_000 });
    }

    // --- hosts never join hosts -------------------------------------

    #[test]
    fn host_never_joins_another_host() {
        for owner in [None, Some(A)] {
            for hosts in [
                vec![seen(A, 0)],
                vec![seen(X, 0)],
                vec![seen(A, 0), seen(X, 0)],
            ] {
                let d = Case {
                    role: Role::Host,
                    owner,
                    hosts,
                    ..Case::default()
                }
                .decide();
                assert_eq!(d, JoinDecision::idle());
            }
        }
    }

    // --- 003: following a new host (S08, S09) ------------------------

    /// Member of A whose saved arrangement holds A and B; A advertises
    /// "member of B" and B advertises the host role.
    fn handed_over() -> Case {
        Case {
            role: Role::Member,
            owner: Some(A),
            owner_advert: Some((Role::Member, Some(B))),
            members: BTreeSet::from([A.to_string(), B.to_string()]),
            hosts: vec![seen(B, LATER)],
            ..Case::default()
        }
    }

    fn joins(fingerprint: &str) -> Follow {
        Follow::Join {
            fingerprint: fingerprint.into(),
        }
    }

    #[test]
    fn transfer_from_the_owner_to_a_member_of_the_arrangement_is_followed() {
        assert_eq!(handed_over().transfer(A, B), joins(B));
        // Also while it still shows as standby (the owner stepped down).
        let c = Case {
            role: Role::Standby,
            ..handed_over()
        };
        assert_eq!(c.transfer(A, B), joins(B));
    }

    #[test]
    fn transfer_is_not_followed_when_any_condition_is_missing() {
        // Not from the owner.
        assert_eq!(handed_over().transfer(X, B), Follow::No);
        // The new host is not in the saved arrangement.
        let c = Case {
            members: BTreeSet::from([A.to_string()]),
            ..handed_over()
        };
        assert_eq!(c.transfer(A, B), Follow::No);
        // The user disconnected.
        let c = Case {
            suspended: true,
            ..handed_over()
        };
        assert_eq!(c.transfer(A, B), Follow::No);
        // Belongs to nobody.
        let c = Case {
            owner: None,
            ..handed_over()
        };
        assert_eq!(c.transfer(A, B), Follow::No);
        // A host never follows.
        let c = Case {
            role: Role::Host,
            ..handed_over()
        };
        assert_eq!(c.transfer(A, B), Follow::No);
        // "To the owner itself" is no hand-over.
        assert_eq!(handed_over().transfer(A, A), Follow::No);
    }

    #[test]
    fn offline_member_follows_when_both_adverts_agree() {
        assert_eq!(handed_over().offline(), joins(B));
    }

    #[test]
    fn offline_member_does_not_follow_when_any_condition_is_missing() {
        let cases = [
            // The owner is not on the network.
            Case {
                owner_advert: None,
                ..handed_over()
            },
            // The owner still advertises the host role.
            Case {
                owner_advert: Some((Role::Host, None)),
                ..handed_over()
            },
            // The owner belongs to somebody else than the host in view.
            Case {
                owner_advert: Some((Role::Member, Some(X))),
                ..handed_over()
            },
            // The owner advertises "standby of B".
            Case {
                owner_advert: Some((Role::Standby, Some(B))),
                ..handed_over()
            },
            // B is not advertising the host role.
            Case {
                hosts: Vec::new(),
                ..handed_over()
            },
            // B is not in the saved arrangement.
            Case {
                members: BTreeSet::from([A.to_string()]),
                ..handed_over()
            },
            // The user disconnected.
            Case {
                suspended: true,
                ..handed_over()
            },
            // Belongs to nobody.
            Case {
                owner: None,
                ..handed_over()
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            assert_eq!(c.offline(), Follow::No, "case {i}");
        }
    }

    #[test]
    fn following_asks_when_confirmation_is_on() {
        let c = Case {
            require_confirm: true,
            ..handed_over()
        };
        let ask = Follow::Ask {
            fingerprint: B.into(),
        };
        assert_eq!(c.transfer(A, B), ask);
        assert_eq!(c.offline(), ask);
    }

    #[test]
    fn following_ignores_the_hosts_seen_memory() {
        // Unlike the automatic join, several hosts seen this run do not
        // turn following into a question.
        for hosts_seen in [2, MAX_REMEMBERED_HOSTS + 1] {
            let c = Case {
                hosts_seen,
                hosts: vec![seen(B, LATER), seen(X, 0)],
                ..handed_over()
            };
            assert_eq!(c.transfer(A, B), joins(B));
            assert_eq!(c.offline(), joins(B));
        }
    }

    // --- 003: removed by a host (S10) ---------------------------------

    #[test]
    fn host_that_removed_this_computer_is_no_candidate_in_the_same_round() {
        let c = Case {
            hosts: vec![seen(A, 0)],
            rounds: BTreeMap::from([(A.to_string(), 7)]),
            declined_rounds: BTreeMap::from([(A.to_string(), 7)]),
            ..Case::default()
        };
        assert_eq!(c.decide(), JoinDecision::idle());
        // Not asked about either, with confirmation on or several hosts.
        let c2 = Case {
            require_confirm: true,
            ..c
        };
        assert_eq!(c2.decide(), JoinDecision::idle());
        let c3 = Case {
            hosts: vec![seen(A, 0), seen(X, 0)],
            ..c2
        };
        assert_eq!(
            c3.decide().verdict,
            Verdict::Prompt(JoinPrompt::Confirm {
                fingerprint: X.into(),
                handed_over: false
            })
        );
    }

    #[test]
    fn host_that_removed_this_computer_is_a_candidate_once_its_round_changes() {
        let c = Case {
            hosts: vec![seen(A, 0)],
            rounds: BTreeMap::from([(A.to_string(), 8)]),
            declined_rounds: BTreeMap::from([(A.to_string(), 7)]),
            ..Case::default()
        };
        assert!(is_auto_join(&c.decide()));
        // An older or missing round is no new one.
        let c = Case {
            hosts: vec![seen(A, 0)],
            declined_rounds: BTreeMap::from([(A.to_string(), 0)]),
            ..Case::default()
        };
        assert_eq!(c.decide(), JoinDecision::idle());
        let c = Case {
            hosts: vec![seen(A, 0)],
            rounds: BTreeMap::from([(A.to_string(), 2)]),
            declined_rounds: BTreeMap::from([(A.to_string(), 3)]),
            ..Case::default()
        };
        assert_eq!(c.decide(), JoinDecision::idle());
        assert!(newer_round(Some(0), u32::MAX), "rounds wrap");
        assert!(!newer_round(Some(u32::MAX), 0));
    }

    #[test]
    fn adverts_do_not_lead_back_to_a_host_that_removed_this_computer() {
        let c = Case {
            rounds: BTreeMap::from([(B.to_string(), 2)]),
            declined_rounds: BTreeMap::from([(B.to_string(), 2)]),
            ..handed_over()
        };
        assert_eq!(c.offline(), Follow::No);
        // The owner's own notice does.
        assert_eq!(c.transfer(A, B), joins(B));
    }
}
