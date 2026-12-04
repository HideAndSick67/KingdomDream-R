# ========================
# Engineering Table
# ========================

ent-CEEngineeringTable = engineering table
    .desc = A place for creating various engineering machine parts.

# ========================
# Machine Parts (components)
# ========================

ent-CEMachinePartEnergyLine1 = energyline
    .desc = Reinforced energy cells connected in a line. A mechanical component often used to create large machines.

ent-CEMachinePartEnergyLine5 = { ent-CEMachinePartEnergyLine1 }
    .desc = { ent-CEMachinePartEnergyLine1.desc }

ent-CEMachinePartCoalDiffuser1 = coal diffuser
    .desc = Glass-carbon energy dissipator. Used as a material for mechanical engineering.

ent-CEMachinePartCoalDiffuser5 = { ent-CEMachinePartCoalDiffuser1 }
    .desc = { ent-CEMachinePartCoalDiffuser1.desc }

ent-CEMachinePartDimensionalMatrix1 = dimensional matrix
    .desc = Fragments of demiplane cores filled with spatial distortions are used as ingredients to create more complex machines.

ent-CEMachinePartDimensionalMatrix5 = { ent-CEMachinePartDimensionalMatrix1 }
    .desc = { ent-CEMachinePartDimensionalMatrix1.desc }

# ========================
# Machine Cores (boards)
# ========================

ent-CEBaseMachineCore = machine core
    .desc = A modular control core containing the circuitry and logic needed to assemble and operate advanced machines.

ent-CEMachineCoreMeltingFurnace = melting furnace machine core
    .desc = A core module for assembling a melting furnace. Contains the control circuits for high-temperature ore processing.

ent-CEMachineCoreRecycler = recycler machine core
    .desc = A core module for assembling a recycler. Contains the control circuits for extracting energy from magical items.

ent-CEMachineCoreDrill = drill machine core
    .desc = A core module for assembling a stationary drill. Contains the control circuits for automated mining operations.

ent-CEMachineCoreCharger = charger machine core
    .desc = A core module for assembling an energy charger. Contains the control circuits for mana infusion into tools and items.

ent-CEMachineCoreFunnel = funnel machine core
    .desc = A core module for assembling a funnel. Contains the control circuits for item collection and distribution.

ent-CEMachineCoreSalaryPlatform = salary platform machine core
    .desc = A core module for assembling a salary platform. Contains the control circuits for automated coin dispensing.

ent-CEMachineCoreHeater = heater machine core
    .desc = A core module for assembling a heater. Contains the control circuits for converting energy into controlled flame.

ent-CEMachineCoreDistributionUnit = distribution unit machine core
    .desc = A core module for assembling a power distribution unit. Contains the control circuits for high-voltage to low-voltage power conversion.

ent-CEMachineCoreAccumulatorVessel = accumulator vessel machine core
    .desc = A core module for assembling an accumulator vessel. Contains the control circuits for magical energy storage.

ent-CEMachineCoreTerminal = terminal machine core
    .desc = A core module for assembling a pipe terminal. Contains the control circuits for pipeline endpoints.

ent-CEMachineCoreGeneratorMagicCapacitor = magic capacitor machine core
    .desc = A core module for assembling an air capacitor. Contains the control circuits for ambient magical energy absorption.

# Trading platform cores

ent-CEMachineCoreTradingBase = trading platform machine core
    .desc = A core module for assembling a trading platform. Contains the control circuits for faction-based trade operations.

ent-CEMachineCoreTradingPlatformEmpireGuard = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Empire Guard

ent-CEMachineCoreTradingPlatformBlackMarket = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Black Market

ent-CEMachineCoreTradingPlatformHomeDecor = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Home Decor

ent-CEMachineCoreTradingPlatformTailors = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Tailors

ent-CEMachineCoreTradingPlatformHorticulture = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Horticulture

ent-CEMachineCoreTradingPlatformDwarfMiners = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Dwarf Miners

ent-CEMachineCoreTradingPlatformAlcohol = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Alcohol

ent-CEMachineCoreTradingPlatformApothecariesGuild = { ent-CEMachineCoreTradingBase }
    .desc = { ent-CEMachineCoreTradingBase.desc }
    .suffix = Apothecaries Guild

# ========================
# Industrial Machines
# ========================

ent-CEMeltingFurnace = melting furnace
    .desc = A large furnace used for smelting ores into refined ingots. Requires magical energy to operate.

ent-CEDrill = stationary drill
    .desc = A large industrial drill capable of breaking through anything with a constant supply of energy. Designed by imperial engineers for mining especially hard ore deposits.

ent-CECharger = energy charger
    .desc = A mechanism that allows filling anything with mana, from tools to goblins.

ent-CERecycler = recycler
    .desc = A large destructive machine used to extract energy from magical items by destroying them. Can also be used to recycle items into basic materials.

ent-CEFunnel = funnel
    .desc = A device that collects items from the surrounding area and channels them into a container or conveyor system.

ent-CEHeater = heater
    .desc = A mechanism that converts energy into a controlled burning flame.

ent-CEConveyorBelt = conveyor belt
    .desc = Transports items in a specified direction.

ent-CEConveyorLadder = conveyor ladder
    .desc = Moves items between levels.

ent-CEConveyorLadderReverse = { ent-CEConveyorLadder }
    .desc = { ent-CEConveyorLadder.desc }
    .suffix = Reverse

ent-CEMachineFrame = machine frame
    .desc = An empty frame used as the base for constructing machines. Insert a machine core and parts to assemble.

ent-CEMachineFrameDestroyed = destroyed machine frame
    .desc = A destroyed machine frame. Its components have been shattered beyond repair.

ent-CESalaryPlatform = salary platform
    .desc = Allows you to quickly receive the salary you are entitled to (if, of course, you are supposed to receive a salary from the empire).

ent-CECashImpact = cash impact
    .desc = VFX

# ========================
# Trading Platforms
# ========================

ent-CETradingPlatformBase = trading platform
    .desc = A platform for trading with the outside world through retail transactions.

ent-CETradingPlatformEmpireGuard = empire Guard trading platform
    .desc = Standard trading platform tied to the Empire Guard faction.

ent-CETradingPlatformBlackMarket = black market trading platform
    .desc = A trading platform servicing black market factions.

ent-CETradingPlatformHomeDecor = home decor trading platform
    .desc = A trading platform tied to the Home Decor faction.

ent-CETradingPlatformTailors = tailors trading platform
    .desc = A trading platform tied to the Tailors faction.

ent-CETradingPlatformHorticulture = horticulture trading platform
    .desc = A trading platform tied to the Horticulture faction.

ent-CETradingPlatformDwarfMiners = dwarf miners trading platform
    .desc = A trading platform tied to the Dwarf Miners faction.

ent-CETradingPlatformAlcohol = alcohol trading platform
    .desc = A trading platform tied to the Alcohol faction.

ent-CETradingPlatformApothecariesGuild = apothecaries guild trading platform
    .desc = A trading platform tied to the Apothecaries Guild faction.

ent-CETradingSellingPlatform = selling platform
    .desc = Allows you to sell any items and structures to the outside world. Fully fill the platform with mana to sell everything you placed on it.

# ========================
# Power Systems
# ========================

ent-CEAccumulatorVesselBase = accumulator vessel
    .desc = A structure that collects magical energy and stores it for later use.

ent-CEAccumulatorVessel = { ent-CEAccumulatorVesselBase }
    .desc = { ent-CEAccumulatorVesselBase.desc }
    .suffix = Charged

ent-CEAccumulatorVesselEmpty = { ent-CEAccumulatorVesselBase }
    .desc = { ent-CEAccumulatorVesselBase.desc }
    .suffix = Empty

ent-CEDistributionUnitBase = power distribution unit
    .desc = Converts high-voltage power from the main grid into low-voltage power suitable for machines and devices.

ent-CEDistributionUnitBasic = { ent-CEDistributionUnitBase }
    .desc = { ent-CEDistributionUnitBase.desc }
    .suffix = Charged

ent-CEDistributionUnitEmpty = { ent-CEDistributionUnitBase }
    .desc = { ent-CEDistributionUnitBase.desc }
    .suffix = Empty

ent-CEPipeTerminalDebug = terminal
    .desc = An endpoint for the pipe network. Currently non-functional.

ent-CEGeneratorMagicCapacitor = air capacitor
    .desc = Absorbs magical energy diffusing in the air, condenses it into a liquid form that can be transported through brass pipes.

# ========================
# Lighting
# ========================

ent-CEWallLightBase = wall lamp
    .desc = A lighting fixture. Consumes energy and produces light.

ent-CEWallLight = { ent-CEWallLightBase }
    .desc = { ent-CEWallLightBase.desc }

ent-CELamppostBase = lamppost
    .desc = A tall post with a lamp, illuminating the surrounding area.

ent-CELamppostSingle = { ent-CELamppostBase }
    .desc = { ent-CELamppostBase.desc }
    .suffix = Single

ent-CELamppostDouble = { ent-CELamppostBase }
    .desc = { ent-CELamppostBase.desc }
    .suffix = Double

ent-CELamppostCurve = { ent-CELamppostBase }
    .desc = { ent-CELamppostBase.desc }
    .suffix = Curved

# ========================
# Airship Wings
# ========================

ent-CEShuttleWingBase = airship wing
    .desc = Giant membrane wings capable, together with magic, of keeping the heaviest objects aloft.

ent-CEShuttleWingSmallR = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Right, Small

ent-CEShuttleWingSmallL = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Left, Small

ent-CEShuttleWingBigL = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Left, Big

ent-CEShuttleWingBigR = { ent-CEShuttleWingBase }
    .desc = { ent-CEShuttleWingBase.desc }
    .suffix = Right, Big

# ========================
# Coal Generator
# ========================

ent-KDCoalGenerator = coal generator
    .desc = A robust generator that burns coal to produce magical energy. Designed for prolonged operation in mining outposts.

ent-KDCoalGeneratorMachineCore = coal generator machine core
    .desc = A modular control core for the coal generator.
