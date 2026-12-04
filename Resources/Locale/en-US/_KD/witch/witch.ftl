# Antag / role
kd-roles-antag-witch-name = Witch
kd-roles-antag-witch-objective = Reach the pinnacle of ritual magic and survive the church's hunt.
kd-roles-antag-witch-briefing = You are a witch living far from civilization in thorny forests and swamps. You practice alchemy and ritual magic, making you an enemy of the church. To peasants you may be a chaotically neutral healer and potion-brewer, but you do not see people as equals — to you they are a resource on your path to mastery. Peaceful roleplay is not forbidden.

witch-round-end-agent-name = witch
objective-issuer-witch = [color=#4b1f4f]Witch[/color]

# Ghost role
ghost-role-information-witch-name = Witch
ghost-role-information-witch-description = A reclusive witch practicing alchemy and ritual magic. Advance to the pinnacle of your craft while avoiding church servants. You may aid peasants or treat them as a resource — the choice is yours.
ghost-role-information-witch-succubus-name = Summoned Succubus
ghost-role-information-witch-succubus-description = A succubus summoned by a witch through a ritual. Serve your mistress and wield the lustful gifts granted to you.

# Skill tree / points
kd-skill-tree-witchcraft-name = Witchcraft
kd-skill-tree-witchcraft-desc = Ritual magic and forbidden branches of the witch's craft.
kd-skill-point-witchcraft = Witchcraft points
kd-skill-popup-witchcraft-added = You gained a witchcraft point.
kd-skill-popup-witchcraft-lost = You lost a witchcraft point.

# Ritual branch skills
kd-skill-witch-ritual-1-name = Ritual Magic I
kd-skill-witch-ritual-1-desc = The foundation of witchcraft. Lets you perform simple rites and prepare sacrifices to empower your magic.

kd-skill-witch-ritual-2-name = Ritual Magic II
kd-skill-witch-ritual-2-desc = A deeper grasp of ritual craft. You draw closer to the pinnacle, but studying lust magic will block this path.

kd-skill-witch-ritual-3-name = Pinnacle of Ritual Magic
kd-skill-witch-ritual-3-desc = The highest stage of ritual mastery. Reaching it fulfills your primary dark ambition.

# Lust branch skills
kd-skill-witch-lust-1-name = Yearning
kd-skill-witch-lust-1-desc = Cast an arousing spell on a target, gradually raising their lust to a noticeable level. (Visible only when the rapport module is enabled.)

kd-skill-witch-lust-2-name = Bewitch
kd-skill-witch-lust-2-desc = Bewitches the chosen character, binding their desire to you.

kd-skill-witch-lust-3-name = Mania
kd-skill-witch-lust-3-desc = After bewitching, inflicts obsessive desire: the target will not calm down until they have sex with the witch. Without prior bewitchment, it only raises lust noticeably.

kd-skill-witch-lust-contraception-name = Barren Ward
kd-skill-witch-lust-contraception-desc = A spell that prevents pregnancy and menstruation for the target.

kd-skill-witch-lust-4-name = Succubus Path
kd-skill-witch-lust-4-desc = Succubus branch: increases orgasm threshold by 50. For a witch on this path, semen becomes the primary food.

kd-skill-witch-lust-5-name = Drain of Vigor
kd-skill-witch-lust-5-desc = Passively drains stamina from a man during sex and transfers it to the witch.

kd-skill-witch-lust-6-name = Ravenous Consumption
kd-skill-witch-lust-6-desc = Upgrades vigor drain: also drains health and converts semen in the witch's body and vagina into health and stamina.

kd-skill-witch-lust-7-name = Sinful Slumber
kd-skill-witch-lust-7-desc = After finishing inside the witch, the character who did so falls asleep for 3 minutes.

kd-skill-witch-lust-8-name = Summon Succubus
kd-skill-witch-lust-8-desc = A ritual to summon a succubus: creates a ghost role of a naked woman with advanced succubus-branch skills. Only one can be summoned.

kd-skill-witch-lust-fertility-name = Bloom of Fertility
kd-skill-witch-lust-fertility-desc = Increases a woman's fertility, raising her chance to become pregnant by 50% for 5 minutes.

# Restrictions / requirements
kd-witch-skill-req-rapport-enabled = Requires the rapport/contact module to be enabled.
kd-witch-skill-req-other-branch = Another branch of witchcraft has already been chosen.
kd-witch-skill-req-bewitch-first = The target must be bewitched first to inflict mania.

# Action messages / speech
kd-witch-lust-increase = {$user} whispers a lewd incantation, and {$target}'s body flushes with growing desire.
kd-witch-lust-increase-speech = I whisper a sweet curse... let desire burn through you, {$target}.

kd-witch-bewitch = {$user} weaves a bewitching charm around {$target}, binding their desire to herself.
kd-witch-bewitch-speech = My will touches your heart... reach for me, {$target}.

kd-witch-mania = {$user} drives {$target} into maddened lust — they will find no peace until they take the witch.
kd-witch-mania-speech = Burn with passion and know no rest until you are with me, {$target}.

kd-witch-mania-lust = {$user} fans a wave of lust within {$target}.
kd-witch-mania-lust-speech = Feel the heat and the sweet shiver, {$target}.

kd-witch-mania-sated = {$target}'s mania finally fades after intimacy with the witch.

kd-witch-contraception = {$user} places a ward on {$target}, averting conception and monthly bleeding.
kd-witch-contraception-speech = May the moon hide your flesh from seed and blood, {$target}.

kd-witch-fertility = {$user} awakens a fervent bloom of fertility within {$target}.
kd-witch-fertility-speech = Let your womb bloom and hunger for seed, {$target}.

kd-witch-succubus-already-summoned = You have already summoned a succubus this round.
kd-witch-succubus-summoned = {$user} completes a depraved rite, and a summoned succubus appears!
kd-witch-succubus-summoned-speech = From darkness and lust, arise, servant of sweet sin!

kd-witch-finish-sleep = {$target} collapses into exhausted sleep after finishing inside {$witch}.

# Chant action
ent-ActionWitchChant = Witch Chant
    .desc = Chant an incantation to complete a ritual at a cauldron.

# Ritual system
kd-witch-ritual-chant-no-cauldron = There is no suitable cauldron nearby to chant over.
kd-witch-ritual-chant-fail = The ritual does not respond. Check the reagents, heat, ingredients, and your knowledge.
kd-witch-ritual-no-chant-needed = This ritual does not require a chant right now.
kd-witch-ritual-ingredient-added = Ritual ingredient added ({$count}/{$total}).
kd-witch-ritual-complete = The ritual "{$ritual}" is complete.

kd-witch-ritual-ingredient-flower = flower

kd-witch-ritual-sheep-name = Draught of Ovine Shape
kd-witch-ritual-sheep-desc = A witch's brew that turns whoever drinks it into a sheep for a short time.
kd-witch-ritual-dispel-curses-name = Draught of Unbinding
kd-witch-ritual-dispel-curses-desc = A witch's brew that dispels and removes curses from whoever drinks it.
kd-witch-ritual-appearance-name = Rite of Borrowed Visage
kd-witch-ritual-appearance-desc = A ritual that prepares a spell allowing the witch to assume the appearance of a remembered person. Prepared spells become available at the pinnacle of ritual magic.

# Reagents / potions
reagent-name-kd-witch-potion-sheep = draught of ovine shape
reagent-desc-kd-witch-potion-sheep = A shimmering ritual brew. Drinking it twists the body into that of a sheep.
reagent-name-kd-witch-potion-dispel-curses = draught of unbinding
reagent-desc-kd-witch-potion-dispel-curses = A clear ritual brew that breaks and dispels curses.

# Guidebook
guide-entry-kd-witch-name = Witchcraft
guide-entry-kd-witch-rituals-name = Witch Rituals
entity-effect-guidebook-witch-dispel-curses =
    { $chance ->
        [1] Dispels
        *[other] dispel
    } curses from the subject


# Witch appearance spell
ent-ActionWitchAssumeAppearance = Assume Appearance
    .desc = Assume the appearance of a remembered character. Choose from the memory tab.
ent-ActionWitchAppearanceRevert = Shed Borrowed Appearance
    .desc = Return to your true form.
kd-witch-appearance-fail = The spell fails to take hold.
kd-witch-appearance-applied = You assume a borrowed appearance.
kd-witch-appearance-reverted = You return to your true form.
kd-witch-appearance-enter = The witch's features twist and reshape into another visage.
kd-witch-appearance-exit = The borrowed visage melts away.

# Memory-targeted curse
ent-ActionWitchCastCurse = Hex of Ill Fortune
    .desc = Curse a remembered character, making them feel as if they ate something foul.
kd-witch-curse-fail = The hex cannot find its target.
kd-witch-curse-target = A wave of nausea and sickness rolls through you, as if you ate something spoiled.
kd-witch-curse-user = You cast a hex upon {$target}.

kd-witch-ritual-curse-name = Rite of Hexing
kd-witch-ritual-curse-desc = A ritual that prepares a hex spell to afflict a character selected from memory.
kd-witch-ritual-dedication-name = Rite of Dedication
kd-witch-ritual-dedication-desc = A costly rite that brews a potion of dedication. A human or elf woman who drinks it gains the ability to become a witch; a man will vomit.
kd-witch-ritual-ingredient-crystal = crystal shard
kd-witch-ritual-ingredient-iron-bar = iron bar
kd-witch-ritual-ingredient-brass-bar = brass bar
kd-witch-ritual-ingredient-silver-coin = silver coin
kd-witch-ritual-ingredient-poppy = sunflower head
kd-witch-ritual-ingredient-lily = cotton
kd-witch-ritual-ingredient-ambrosia = garlic
kd-witch-ritual-ingredient-wood = wooden planks
kd-witch-ritual-ingredient-cloth = cloth
kd-witch-ritual-ingredient-bone = bone
kd-witch-ritual-ingredient-biomass = ash

# Dedication potion
reagent-name-kd-witch-potion-dedication = potion of dedication
reagent-desc-kd-witch-potion-dedication = A thick, dark potion of witchly initiation.
entity-effect-guidebook-witch-dedication =
    { $chance ->
        [1] Initiates
        *[other] initiate
    } an eligible woman into witchcraft, or makes an ineligible drinker vomit.

# Sleep-poison apple
ent-ActionWitchPoisonApple = Sleep-Soaked Apple
    .desc = Poisons an apple to put whoever eats it to sleep for 5 minutes. Costs 60 mana.
kd-skill-witch-ritual-sleep-apple-name = Sleep-Soaked Apple
kd-skill-witch-ritual-sleep-apple-desc = Lets you poison an apple so that whoever eats it falls asleep for 5 minutes. Costs 60 mana.
kd-witch-poison-apple-invalid = Only an apple can be poisoned.
kd-witch-poison-apple-already = This apple is already poisoned.
kd-witch-poison-apple-done = You soak {$item} with a sleeping draught.
kd-witch-poison-apple-sleep = Your eyelids grow heavy as an irresistible sleep takes you.
kd-witch-poison-apple-sleep-user = {$target} falls asleep after eating the poisoned apple.

# Wondrous kiss
ent-ActionWitchWondrousKiss = Wondrous Kiss
    .desc = A bewitching kiss that gradually raises lust. If the groin is selected and uncovered, the victim climaxes and a male victim's semen is taken into the witch's digestion.
kd-skill-witch-lust-wondrous-kiss-name = Wondrous Kiss
kd-skill-witch-lust-wondrous-kiss-desc = A succubus-branch kiss that bewitches the victim and gradually raises their lust. If the groin is selected and uncovered, the victim climaxes and a male victim's semen is taken into the witch's digestion.
kd-witch-wondrous-kiss = {$user} gives {$target} a wondrous, intoxicating kiss.
kd-witch-wondrous-kiss-speech = Let my kiss bind you to me, {$target}.
kd-witch-wondrous-kiss-orgasm = {$target}'s body shudders in a sudden wave of pleasure.

# Succubus semen diet
kd-skill-witch-lust-semen-diet-name = Seed Sustenance
kd-skill-witch-lust-semen-diet-desc = The succubus' body rejects ordinary food and drink, causing nausea and refusing to digest it. Only semen can sustain her.
kd-witch-semen-diet-reject = Your body rejects this - only semen can nourish you now. Nausea churns in your stomach.
