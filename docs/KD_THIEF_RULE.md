# Стартовый профиль вора КД

Источники: `Content.Server/_CE/GameTicking/CEThiefRuleSystem.cs` и
`Resources/Prototypes/_CE/GameRules/roundstart.yml` в KingdomDream @
`bb84097c31a1bab3c6d1712fb9aab865ca1e56c4`.

Компонент `CEThiefRule` на сущности игрового правила подключает выдачу дерева и
одного стартового очка только при событии назначения этого правила и при наличии
`CESkillStorage` у выбранного персонажа. Ванильные правила не затронуты.
Дерево не означает, что навык `Pickpocketing` уже изучен.

До полноценного запуска `CEGameRuleThieves` нужны отдельно:
- адаптация исходного `AntagSelection.definitions` и момента выбора
  `IntraPlayerSpawn` к нативному `AntagSelection`;
- зависимости целей, снаряжения и профилей навыков из оригинального набора ресурсов.
