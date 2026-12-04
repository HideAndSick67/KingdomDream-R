cmd-ck-desc = Блокирует все должности, кроме перечисленных. Временная блокировка снимается после того, как игрок отыграет нужное время на разрешённых должностях.
cmd-ck-help = Использование: ck <игрок> <время|permanent> [должность...]
cmd-ck-wrong-args = Недостаточно аргументов. Использование: ck <игрок> <время|permanent> [должность...]
cmd-ck-invalid-duration = Неверное время: { $value }. Используйте 10, 10h, 1d2h30m или permanent.
cmd-ck-job-not-found = Должность { $job } не существует.
cmd-ck-player-not-found = Игрок { $player } не найден.
cmd-ck-applied-timed = Игроку { $player } заблокированы все должности, кроме: { $jobs }. Требуется отыграть: { $time }.
cmd-ck-applied-permanent = Игроку { $player } навсегда заблокированы все должности, кроме: { $jobs }.
cmd-ck-hint-player = [игрок]
cmd-ck-hint-duration = [время|permanent]
cmd-ck-hint-job = [должность]

cmd-ckunlock-desc = Снимает блокировку ролей с игрока.
cmd-ckunlock-help = Использование: ckunlock <игрок>
cmd-ckunlock-wrong-args = Использование: ckunlock <игрок>
cmd-ckunlock-not-found = У игрока { $player } нет блокировки ролей.
cmd-ckunlock-removed = С игрока { $player } снята блокировка ролей.

cmd-cklist-desc = Показывает активные блокировки ролей.
cmd-cklist-help = Использование: cklist [игрок]
cmd-cklist-wrong-args = Использование: cklist [игрок]
cmd-cklist-empty = Активных блокировок ролей нет.
cmd-cklist-permanent = навсегда
cmd-cklist-remaining = осталось { $time }
cmd-cklist-required = требуется { $time }
cmd-cklist-entry = { $player }: доступные должности: { $jobs }; { $remaining }
