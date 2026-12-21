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

use std::collections::BTreeSet;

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

/// Apply the rule table in the module docs.
pub fn decide_join(ctx: &JoinContext<'_>) -> JoinDecision {
    if ctx.role == Role::Host {
        return JoinDecision::idle();
    }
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
            }
        }
    }

    impl Case {
        fn decide(&self) -> JoinDecision {
            decide_join(&JoinContext {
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
            })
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
                fingerprint: X.into()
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
                fingerprint: B.into()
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
                        fingerprint: X.into()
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
                fingerprint: A.into()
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
                    fingerprint: A.into()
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
}
