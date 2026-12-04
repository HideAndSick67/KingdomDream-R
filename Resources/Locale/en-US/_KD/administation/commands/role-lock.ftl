cmd-ck-desc = Blocks every job except the listed ones. Timed locks are lifted after the player spends the required playtime in the allowed jobs.
cmd-ck-help = Usage: ck <player> <time|permanent> [job...]
cmd-ck-wrong-args = Not enough arguments. Usage: ck <player> <time|permanent> [job...]
cmd-ck-invalid-duration = Invalid duration: { $value }. Use 10, 10h, 1d2h30m or permanent.
cmd-ck-job-not-found = Job { $job } does not exist.
cmd-ck-player-not-found = Player { $player } not found.
cmd-ck-applied-timed = Role lock applied to { $player }: allowed jobs: { $jobs }; required playtime: { $time }.
cmd-ck-applied-permanent = Permanent role lock applied to { $player }: allowed jobs: { $jobs }.
cmd-ck-hint-player = [player]
cmd-ck-hint-duration = [time|permanent]
cmd-ck-hint-job = [job]

cmd-ckunlock-desc = Removes a role lock from a player.
cmd-ckunlock-help = Usage: ckunlock <player>
cmd-ckunlock-wrong-args = Usage: ckunlock <player>
cmd-ckunlock-not-found = Player { $player } does not have a role lock.
cmd-ckunlock-removed = Role lock removed from { $player }.

cmd-cklist-desc = Lists active role locks.
cmd-cklist-help = Usage: cklist [player]
cmd-cklist-wrong-args = Usage: cklist [player]
cmd-cklist-empty = No active role locks.
cmd-cklist-permanent = permanent
cmd-cklist-remaining = { $time } left
cmd-cklist-required = requires { $time }
cmd-cklist-entry = { $player }: allowed jobs: { $jobs }; { $remaining }
