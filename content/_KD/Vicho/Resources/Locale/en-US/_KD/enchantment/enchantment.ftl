# © _KD by PvrG
# ── Enchantment system ────────────────────────────────────────────────────────

# Examine header
kd-enchant-examine-header = [color=gold]Enchantments:[/color]

# Trigger labels (used in examine)
kd-enchant-trigger-onequip = while worn
kd-enchant-trigger-ininventory = while in inventory
kd-enchant-trigger-inhand = while held
kd-enchant-trigger-onactivate = on activation
kd-enchant-trigger-onactivateonce = on first activation
kd-enchant-trigger-permanent = always

# Effect descriptions
kd-enchant-mana-regen-desc = Mana regeneration: { $value }/sec
kd-enchant-health-regen-desc = Health regeneration: { $value }/sec
kd-enchant-stamina-regen-desc = Stamina regeneration: { $value }/sec
kd-enchant-speed-desc = Movement speed: { $value }
kd-enchant-max-health-desc = Max health: { $value }
kd-enchant-attack-speed-desc = Attack speed: { $value }
kd-enchant-ignite-desc = Ignite: target starts burning on hit (+{ $value } fire stacks)
kd-enchant-undead-bane-desc = Undead bane: undead (vampires, zombies) bursts into flame on hit, on clicking the item, or on picking it up (+{ $value } fire stacks)
kd-enchant-bonus-damage-desc = Bonus damage ({ $type }): +{ $value }
kd-enchant-skill-points-desc = Grants { $value } skill points ({ $type })

# Activation messages
kd-enchant-activated-once = The enchantment activates and is consumed!

# Enchantment table UI / popups
kd-enchant-table-apply = Enchant
kd-enchant-table-no-item = Place an item in the enchantment slot first.
kd-enchant-table-cant-apply = Cannot apply this enchantment: requirements not met or enchantment limit reached.
kd-enchant-table-success = Enchantment applied successfully!
kd-enchant-table-no-skill = You need to learn the Sorcerer skill to use this table.

kd-enchant-table-slot-item = Enchantment Table
kd-enchant-table-slot-resource = Crystal
kd-enchant-table-crystal-count = Crystals: { $count }

# Table description panel
kd-enchant-table-value-range = Value range: { $min } – { $max }
kd-enchant-table-requirements = Requirements:

# Tome names
ent-KDTomeSorcerer = tome of sorcery
    .desc = An ancient grimoire pulsating with arcane energy. Grants 1 Sorcerer skill point when read.

ent-KDTomeEducation = tome of education
    .desc = A well-worn textbook filled with fundamental knowledge. Grants 1 Education skill point when read.

ent-KDEnchantmentTableAdmin = admin enchantment table
    .desc = An all-powerful enchanting table. Any enchantment is available instantly and for free.

# Recipe categories
kd-enchant-category-offensive = Offensive
kd-enchant-category-defensive = Defensive
kd-enchant-category-utility = Utility
kd-enchant-category-enchantmentoffensive = Offensive Enchantments
kd-enchant-category-enchantmentdefensive = Defensive Enchantments
kd-enchant-category-enchantmentutility = Utility Enchantments
