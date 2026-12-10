//! Who is playing: the checked player identity and the rule that gives a gamepad to a player
//! (research R1, R4 of `specs/012-m7-local-co-op`).
//!
//! Every per-player value in the game is indexed by a [`PlayerId`], so no code singles out "the
//! second hero": player 2 is simply the player whose index is 2. Both items here are plain data
//! with no Godot types, so their rules are unit-tested.

/// How many players can play at once on one machine.
pub const MAX_PLAYERS: usize = 2;

/// One player, 1 or 2. Built only by [`PlayerId::try_new`] (or the two constants), so an index of
/// 0 or 3 can never reach the game's rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlayerId(u8);

impl PlayerId {
    /// Player 1, who starts every run.
    pub const ONE: PlayerId = PlayerId(1);
    /// Player 2, who joins with their attack button.
    pub const TWO: PlayerId = PlayerId(2);

    /// The player with `index` (1 or 2), or `None` for any other number.
    pub fn try_new(index: i64) -> Option<PlayerId> {
        match index {
            1 => Some(Self::ONE),
            2 => Some(Self::TWO),
            _ => None,
        }
    }

    /// Every player, lower index first: the order the game steps and settles ties in.
    pub fn all() -> [PlayerId; MAX_PLAYERS] {
        [Self::ONE, Self::TWO]
    }

    /// The player's number, 1 or 2: the one in action names (`p2_attack`) and in GDScript.
    pub fn index(self) -> i64 {
        i64::from(self.0)
    }

    /// The player's place in a `[T; MAX_PLAYERS]` array: 0 or 1.
    pub fn slot(self) -> usize {
        usize::from(self.0) - 1
    }
}

/// A press on a gamepad that may claim it: its attack button, or any other button or D-pad
/// direction. Stick motion never claims a pad, so a drifting stick cannot take one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadPress {
    /// The attack button (the bottom face button).
    Attack,
    /// Any other button, or a D-pad direction.
    Other,
}

/// What a press on a gamepad did to the claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadOutcome {
    /// The pad was already this player's; nothing changes.
    Owned(PlayerId),
    /// The pad is now this player's.
    Claimed(PlayerId),
    /// Attack on a free pad before player 2 joined: the pad is player 2's and player 2 joins.
    JoinWith(PlayerId),
    /// Nobody can take the pad (both players hold one, or player 1 holds one before the join).
    Ignored,
}

/// Which gamepad, by device id, each player holds: at most one each, kept until the game closes,
/// so a pad unplugged and plugged back in (same id) returns to its player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PadClaims {
    devices: [Option<i64>; MAX_PLAYERS],
}

impl PadClaims {
    /// The device `player` holds, if any.
    pub fn device(&self, player: PlayerId) -> Option<i64> {
        self.devices[player.slot()]
    }

    /// The player holding `device`, if any.
    pub fn owner(&self, device: i64) -> Option<PlayerId> {
        PlayerId::all()
            .into_iter()
            .find(|player| self.devices[player.slot()] == Some(device))
    }

    /// A press on `device` (clarified rule, FR-004): a claimed pad stays with its player. A free
    /// pad, before player 2 has joined, goes to player 2 with a join on attack and to player 1 on
    /// anything else; once player 2 has joined, to player 1 if they hold none, else player 2. A
    /// player never holds two pads.
    pub fn press(&mut self, device: i64, press: PadPress, p2_joined: bool) -> PadOutcome {
        if let Some(owner) = self.owner(device) {
            return PadOutcome::Owned(owner);
        }
        let free = |claims: &Self, player: PlayerId| claims.device(player).is_none();
        let (player, outcome): (PlayerId, fn(PlayerId) -> PadOutcome) = match (p2_joined, press) {
            (false, PadPress::Attack) => (PlayerId::TWO, PadOutcome::JoinWith),
            (false, PadPress::Other) => (PlayerId::ONE, PadOutcome::Claimed),
            (true, _) => match PlayerId::all().into_iter().find(|p| free(self, *p)) {
                Some(player) => (player, PadOutcome::Claimed),
                None => return PadOutcome::Ignored,
            },
        };
        if !free(self, player) {
            return PadOutcome::Ignored;
        }
        self.devices[player.slot()] = Some(device);
        outcome(player)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_and_two_are_players() {
        assert_eq!(PlayerId::try_new(0), None);
        assert_eq!(PlayerId::try_new(3), None);
        assert_eq!(PlayerId::try_new(-1), None);
        assert_eq!(PlayerId::try_new(1), Some(PlayerId::ONE));
        assert_eq!(PlayerId::try_new(2), Some(PlayerId::TWO));
    }

    #[test]
    fn players_come_in_index_order_with_their_slots() {
        assert_eq!(MAX_PLAYERS, 2);
        assert_eq!(PlayerId::all(), [PlayerId::ONE, PlayerId::TWO]);
        assert_eq!(PlayerId::ONE.slot(), 0);
        assert_eq!(PlayerId::TWO.slot(), 1);
        assert_eq!(PlayerId::ONE.index(), 1);
        assert_eq!(PlayerId::TWO.index(), 2);
    }

    #[test]
    fn with_no_pads_nobody_holds_one() {
        let claims = PadClaims::default();
        assert_eq!(claims.device(PlayerId::ONE), None);
        assert_eq!(claims.device(PlayerId::TWO), None);
        assert_eq!(claims.owner(0), None);
    }

    #[test]
    fn attack_on_a_free_pad_before_the_join_brings_player_two_with_it() {
        let mut claims = PadClaims::default();
        assert_eq!(
            claims.press(0, PadPress::Attack, false),
            PadOutcome::JoinWith(PlayerId::TWO)
        );
        assert_eq!(claims.device(PlayerId::TWO), Some(0));
    }

    #[test]
    fn another_press_first_gives_the_pad_to_player_one() {
        let mut claims = PadClaims::default();
        assert_eq!(
            claims.press(0, PadPress::Other, false),
            PadOutcome::Claimed(PlayerId::ONE)
        );
        // Now it is player 1's: attack on it attacks, it does not join player 2.
        assert_eq!(
            claims.press(0, PadPress::Attack, false),
            PadOutcome::Owned(PlayerId::ONE)
        );
    }

    #[test]
    fn before_the_join_a_second_pad_is_ignored_once_player_one_holds_one() {
        let mut claims = PadClaims::default();
        claims.press(0, PadPress::Other, false);
        assert_eq!(claims.press(1, PadPress::Other, false), PadOutcome::Ignored);
        // Its attack still brings player 2 in with it.
        assert_eq!(
            claims.press(1, PadPress::Attack, false),
            PadOutcome::JoinWith(PlayerId::TWO)
        );
    }

    #[test]
    fn after_the_join_free_pads_go_to_whoever_has_none() {
        let mut claims = PadClaims::default();
        assert_eq!(
            claims.press(4, PadPress::Attack, true),
            PadOutcome::Claimed(PlayerId::ONE)
        );
        assert_eq!(
            claims.press(5, PadPress::Other, true),
            PadOutcome::Claimed(PlayerId::TWO)
        );
        assert_eq!(claims.press(6, PadPress::Attack, true), PadOutcome::Ignored);
        assert_eq!(claims.owner(6), None);
    }

    #[test]
    fn player_two_who_joined_on_keys_takes_a_pad_when_player_one_has_one() {
        let mut claims = PadClaims::default();
        claims.press(0, PadPress::Other, false);
        assert_eq!(
            claims.press(1, PadPress::Other, true),
            PadOutcome::Claimed(PlayerId::TWO)
        );
    }

    #[test]
    fn a_replugged_pad_returns_to_its_player() {
        let mut claims = PadClaims::default();
        claims.press(3, PadPress::Attack, false);
        // Unplugged and plugged back in with the same id: still player 2's.
        assert_eq!(
            claims.press(3, PadPress::Other, true),
            PadOutcome::Owned(PlayerId::TWO)
        );
    }
}
