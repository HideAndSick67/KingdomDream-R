# The engine resolves an entity's displayed name/description from the Fluent message
# "ent-<PrototypeId>" (LocalizationManager.CalcEntityLoc), not from the prototype's
# name:/description: fields. These aliases re-export the localisation keys so the objectives
# show translated names instead of the raw key.

ent-NecromancerServantObjective = { necromancer-objective-servants-name }
    .desc = { necromancer-objective-servants-desc }

ent-NecromancerSkillPointsObjective = { necromancer-objective-max-necromancy-name }
    .desc = { necromancer-objective-max-necromancy-desc }