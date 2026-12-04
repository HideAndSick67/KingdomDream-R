# ========================
# Инженерный стол
# ========================

ent-CEEngineeringTable = инженерный стол
    .desc = Место для создания различных инженерных деталей и механизмов.

# ========================
# Компоненты механизмов
# ========================

ent-CEMachinePartEnergyLine1 = энерголиния
    .desc = Усиленные энергетические ячейки, соединённые в линию. Механический компонент, часто используемый для создания крупных машин.

ent-CEMachinePartEnergyLine5 = { ent-CEMachinePartEnergyLine1 }
    .desc = { ent-CEMachinePartEnergyLine1.desc }

ent-CEMachinePartCoalDiffuser1 = угольный рассеиватель
    .desc = Стекло-углеродный энергетический рассеиватель. Используется как материал для механического строительства.

ent-CEMachinePartCoalDiffuser5 = { ent-CEMachinePartCoalDiffuser1 }
    .desc = { ent-CEMachinePartCoalDiffuser1.desc }

ent-CEMachinePartDimensionalMatrix1 = пространственная матрица
    .desc = Фрагменты ядер демиплана, наполненные пространственными искажениями. Используются как ингредиенты для создания более сложных машин.

ent-CEMachinePartDimensionalMatrix5 = { ent-CEMachinePartDimensionalMatrix1 }
    .desc = { ent-CEMachinePartDimensionalMatrix1.desc }

# ========================
# Ядра механизмов
# ========================

ent-CEBaseMachineCore = машинное ядро
    .desc = Модульное управляющее ядро, содержащее электронику и логику, необходимые для сборки и работы сложных машин.

ent-CEMachineCoreMeltingFurnace = машинное ядро плавильной печи
    .desc = Модуль ядра для сборки плавильной печи. Содержит управляющие схемы для высокотемпературной переработки руды.

ent-CEMachineCoreRecycler = машинное ядро переработчика
    .desc = Модуль ядра для сборки переработчика. Содержит управляющие схемы для извлечения энергии из магических предметов.

ent-CEMachineCoreDrill = машинное ядро дрели
    .desc = Модуль ядра для сборки стационарной дрели. Содержит управляющие схемы для автоматизированной добычи руды.

ent-CEMachineCoreCharger = машинное ядро зарядной станции
    .desc = Модуль ядра для сборки энергозарядной станции. Содержит управляющие схемы для насыщения инструментов и предметов маной.

ent-CEMachineCoreFunnel = машинное ядро воронки
    .desc = Модуль ядра для сборки воронки. Содержит управляющие схемы для сбора и распределения предметов.

ent-CEMachineCoreSalaryPlatform = машинное ядро платформы зарплаты
    .desc = Модуль ядра для сборки платформы зарплаты. Содержит управляющие схемы для автоматической выдачи монет.

ent-CEMachineCoreHeater = машинное ядро нагревателя
    .desc = Модуль ядра для сборки нагревателя. Содержит управляющие схемы для преобразования энергии в контролируемое пламя.

ent-CEMachineCoreDistributionUnit = машинное ядро блока распределения
    .desc = Модуль ядра для сборки блока распределения энергии. Содержит управляющие схемы для понижения напряжения с высоковольтной сети.

ent-CEMachineCoreAccumulatorVessel = машинное ядро аккумулятора
    .desc = Модуль ядра для сборки аккумуляторного сосуда. Содержит управляющие схемы для накопления магической энергии.

ent-CEMachineCoreTerminal = машинное ядро терминала
    .desc = Модуль ядра для сборки терминала трубопровода. Содержит управляющие схемы для конечных точек трубопроводной сети.

ent-CEMachineCoreGeneratorMagicCapacitor = машинное ядро воздушного конденсатора
    .desc = Модуль ядра для сборки воздушного конденсатора. Содержит управляющие схемы для поглощения магической энергии из воздуха.

# Ядра торговых платформ

ent-CEMachineCoreTradingBase = машинное ядро торговой платформы
    .desc = Модуль ядра для сборки торговой платформы. Содержит управляющие схемы для торговли с внешним миром.

ent-CEMachineCoreTradingPlatformEmpireGuard = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Имперская стража

ent-CEMachineCoreTradingPlatformBlackMarket = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Чёрный рынок

ent-CEMachineCoreTradingPlatformHomeDecor = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Домашний декор

ent-CEMachineCoreTradingPlatformTailors = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Портные

ent-CEMachineCoreTradingPlatformHorticulture = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Садоводство

ent-CEMachineCoreTradingPlatformDwarfMiners = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Гномьи шахтёры

ent-CEMachineCoreTradingPlatformAlcohol = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Алкоголь

ent-CEMachineCoreTradingPlatformApothecariesGuild = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Гильдия аптекарей

# ========================
# Промышленные машины
# ========================

ent-CEMeltingFurnace = плавильная печь
    .desc = Большая печь, используемая для переплавки руды в отливки. Для работы требует магическую энергию.

ent-CECharger = энергозарядная станция
    .desc = Механизм, который позволяет заполнять маной что угодно, от инструментов до гоблинов.

ent-CEDrill = стационарная дрель
    .desc = Большая промышленная дрель, способная разрушить что угодно при постоянной подаче энергии. Она была разработана имперскими инженерами для добычи особо твёрдых рудных залежей.

ent-CERecycler = переработчик
    .desc = Большая разрушительная машина, используемая для извлечения энергии из магических предметов путём их уничтожения. Также может использоваться как способ переработки предметов в базовые материалы.

ent-CEFunnel = воронка
    .desc = Устройство, которое собирает предметы из окружающей области и направляет их в контейнер или на конвейерную систему.

ent-CEHeater = нагреватель
    .desc = Механизм, который преобразует энергию в контролируемое горящее пламя.

ent-CEConveyorBelt = конвейерная лента
    .desc = Транспортирует предметы в указанном направлении.

ent-CEConveyorLadder = конвейерная лестница
    .desc = Перемещает предметы между уровнями.

ent-CEConveyorLadderReverse = { ent-CEConveyorLadder }
    .desc = { ent-CEConveyorLadder.desc }
    .suffix = Обратная

ent-CEMachineFrame = рама машины
    .desc = Пустая рама, используемая в качестве основы для сборки машин. Вставьте машинное ядро и компоненты для сборки.

ent-CEMachineFrameDestroyed = разрушенная рама машины
    .desc = Разрушенная рама машины. Её компоненты разбиты beyond repair.

ent-CESalaryPlatform = платформа зарплаты
    .desc = Позволяет быстро получить зарплату, на которую вы имеете право (если, конечно, вам положена зарплата от империи).

ent-CECashImpact = эффект наличных
    .desc = Визуальный эффект.

# ========================
# Торговые платформы
# ========================

ent-CETradingPlatformBase = торговая платформа
    .desc = Платформа для торговли с внешним миром через розничные торговые сделки.

ent-CETradingPlatformEmpireGuard = торговая платформа Имперской стражи
    .desc = Стандартная торговая платформа, привязанная к фракции Имперской стражи.

ent-CETradingPlatformBlackMarket = торговая платформа чёрного рынка
    .desc = Торговая платформа, обслуживающая фракции чёрного рынка.

ent-CETradingPlatformHomeDecor = торговая платформа домашнего декора
    .desc = Торговая платформа, привязанная к фракции Домашний декор.

ent-CETradingPlatformTailors = торговая платформа портных
    .desc = Торговая платформа, привязанная к фракции Портные.

ent-CETradingPlatformHorticulture = торговая платформа садоводства
    .desc = Торговая платформа, привязанная к фракции Садоводство.

ent-CETradingPlatformDwarfMiners = торговая платформа гномьих шахтёров
    .desc = Торговая платформа, привязанная к фракции Гномьи шахтёры.

ent-CETradingPlatformAlcohol = алкогольная торговая платформа
    .desc = Торговая платформа, привязанная к фракции Алкоголь.

ent-CETradingPlatformApothecariesGuild = торговая платформа гильдии аптекарей
    .desc = Торговая платформа, привязанная к фракции Гильдия аптекарей.

ent-CETradingSellingPlatform = продающая платформа
    .desc = Позволяет продавать любые предметы и структуры во внешний мир. Полностью заполните платформу маной, чтобы продать всё, что вы на неё поместили.

# ========================
# Энергетические системы
# ========================

ent-CEAccumulatorVesselBase = аккумуляторный сосуд
    .desc = Структура, которая собирает магическую энергию и хранит её для последующего использования.

ent-CEAccumulatorVessel = { ent-CEAccumulatorVesselBase }
    .desc = { ent-CEAccumulatorVesselBase.desc }
    .suffix = Заряжен

ent-CEAccumulatorVesselEmpty = { ent-CEAccumulatorVesselBase }
    .desc = { ent-CEAccumulatorVesselBase.desc }
    .suffix = Пусто

ent-CEDistributionUnitBase = блок распределения энергии
    .desc = Преобразует высоковольтную энергию из основной сети в низковольтную, подходящую для машин и устройств.

ent-CEDistributionUnitBasic = { ent-CEDistributionUnitBase }
    .desc = { ent-CEDistributionUnitBase.desc }
    .suffix = Заряжен

ent-CEDistributionUnitEmpty = { ent-CEDistributionUnitBase }
    .desc = { ent-CEDistributionUnitBase.desc }
    .suffix = Пусто

ent-CEPipeTerminalDebug = терминал
    .desc = Конечная точка трубопроводной сети. В данный момент не работает.

ent-CEGeneratorMagicCapacitor = воздушный конденсатор
    .desc = Поглощает магическую энергию, диффундирующую в воздухе, и конденсирует её в жидкую форму, которую можно транспортировать по латунным трубам.

# ========================
# Освещение
# ========================

ent-CEWallLightBase = настенная лампа
    .desc = Осветительный прибор. Потребляет энергию и производит свет.

ent-CEWallLight = { ent-CEWallLightBase }
    .desc = { ent-CEWallLightBase.desc }

ent-CELamppostBase = фонарный столб
    .desc = Высокий столб с фонарём, освещающий окружающие территории.

ent-CELamppostSingle = { ent-CELamppostBase }
    .desc = { ent-CELamppostBase.desc }
    .suffix = Одинарный

ent-CELamppostDouble = { ent-CELamppostBase }
    .desc = { ent-CELamppostBase.desc }
    .suffix = Двойной

ent-CELamppostCurve = { ent-CELamppostBase }
    .desc = { ent-CELamppostBase.desc }
    .suffix = Изогнутый

# ========================
# Крылья дирижабля
# ========================

ent-CEShuttleWingBase = крыло дирижабля
    .desc = Гигантские перепончатые крылья, способные, вместе с магией, удерживать в воздухе самые тяжёлые объекты.

ent-CEShuttleWingSmallR = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Правое, Малое

ent-CEShuttleWingSmallL = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Левое, Малое

ent-CEShuttleWingBigL = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Левое, Большое

ent-CEShuttleWingBigR = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Правое, Большое

# ========================
# Угольный генератор
# ========================

ent-KDCoalGenerator = угольный генератор
    .desc = Надёжный генератор, сжигающий уголь для производства магической энергии. Разработан для длительной работы в шахтёрских лагерях.

ent-KDCoalGeneratorMachineCore = ядро угольного генератора
    .desc = Модульное управляющее ядро для угольного генератора.
