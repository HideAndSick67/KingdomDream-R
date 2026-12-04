## Magic word schools
kd-magic-school-vitalis-name = Vitalis
kd-magic-school-lumen-name = Lumen
kd-magic-school-aqua-name = Aqua

## Word spells
kd-word-spell-cure-wounds-name = Cure Wounds
kd-word-spell-cure-wounds-desc = A healing incantation that mends flesh when its words are spoken in the correct sequence.

kd-word-spell-sphere-of-light-name = Sphere of Light
kd-word-spell-sphere-of-light-desc = A luminous incantation that conjures a sphere of light.

kd-word-spell-water-creation-name = Water Creation
kd-word-spell-water-creation-desc = An incantation that shapes water from magic.

## Word books
kd-magic-word-book-header = Spell Tome of {$school}
kd-magic-word-book-header-generic = Arcane Spell Tome
kd-magic-word-book-entry = {$spell}: {$words}

## Spell memory / usage
kd-magic-spell-need-decipher = The words are meaningless to you.
kd-magic-spell-need-memory = You lack the training to hold a spell in mind.
kd-magic-spell-must-hold-source = You must hold the spell source in your hand.
kd-magic-spell-no-slots = You cannot remember another spell permanently.
kd-magic-spell-memorized = You memorize the spell: {$spell}.
kd-magic-spell-forgotten = The spell fades from your memory: {$spell}.
kd-magic-spell-read-failed = The inscription makes no sense.
kd-magic-spell-wrong-sequence = The sequence is wrong, and the inscription burns away!
kd-magic-spell-inscribed = The spell has been inscribed.
kd-magic-spell-sealed = The spell sheet is sealed.
kd-magic-spell-already-sealed = This spell sheet is already sealed.
kd-magic-spell-no-inscription = There is no valid inscription on this sheet.
kd-magic-spell-unsealed-inscription = The sheet bears an unfinished magical inscription.
kd-magic-spell-examine-gibberish = The page is covered in strange, indecipherable words.
kd-magic-spell-examine-spell = Inscribed spell: {$spell}
kd-magic-spell-examine-sealed = The inscription is sealed.
kd-magic-spell-examine-unsealed = The inscription is not yet sealed.
kd-magic-spell-book-title = Spellbook: {$school}
kd-magic-spell-sheet-name = spell sheet ({$spell})
kd-magic-spell-sheet-desc = A sheet inscribed with a spell word sequence.
kd-magic-spell-sheet-sealed-desc = A sealed sheet inscribed with a spell word sequence.
kd-magic-spell-table = Spell Research Table
kd-magic-spell-table-desc = A table for composing and inscribing spell word sequences.
kd-magic-spellbook-name = Spellbook
kd-magic-spellbook-desc = A book that can hold up to six inscribed spell sheets.
kd-magic-seal-name = Magic Seal
kd-magic-seal-desc = A seal used to finalize inscribed spell sheets.

## Spell table UI
kd-magic-table-book = Book
kd-magic-table-no-book = Insert a book to search for words
kd-magic-table-paper = Paper
kd-magic-table-no-paper = Insert paper to inscribe
kd-magic-table-words = Word Cards
kd-magic-table-no-words = No word cards are available this cycle.
kd-magic-table-word-card-tip = Add the word "{$word}" to the sequence
kd-magic-table-hints = Hints (Word Insight skill)
kd-magic-table-no-hints = Skill not learned — no hints available.
kd-magic-table-hint-line = {$spell} ({$school}): first — {$first}; next — {$partial}
kd-magic-table-hint-possible = May become: {$spell} ({$school}) — {$first} → {$partial} → ?
kd-magic-table-no-candidates = No spell matches this sequence yet.
kd-magic-table-history = Failed attempt history
kd-magic-table-no-history = No failed attempts yet.
kd-magic-table-history-line = {$index}. {$words}
kd-magic-table-paper-index = Sheet {$index}/{$total}
kd-magic-table-middle = Composition
kd-magic-table-middle-hint = Click word cards to add them here. Click arranged words to remove.
kd-magic-table-preview = Paper Preview
kd-magic-table-try-write = Write & Try
kd-magic-table-seal = Seal Spell
kd-magic-table-clear = Clear
kd-magic-table-prev = <
kd-magic-table-next = >
kd-magic-table-page = Page {$page}/{$total}
kd-magic-table-eject = Take
kd-magic-table-seal-on-table = Seal on table
kd-magic-table-seal-item = Seal
kd-magic-table-seal-hint = Drag or click the seal onto the paper to seal it
kd-magic-table-seal-missing = No seal
kd-magic-spell-stamp-text = Stamped
kd-magic-table-seal-armed = Seal ready - click paper
kd-magic-table-need-paper-quill = Insert paper and hold a writing tool in your hand.
kd-magic-table-arrange-first = Arrange word cards in the middle first.
kd-magic-table-need-paper-seal = Insert paper and place a magic seal on the table.
kd-magic-table-status = Book: {$book ->
    [true] yes
    *[false] no
} | Paper: {$paper ->
    [true] yes
    *[false] no
} | Quill in hand: {$quill ->
    [true] yes
    *[false] no
} | Seal: {$seal ->
    [true] yes
    *[false] no
}

## Slots
spell-book-slot = Book
spell-paper-slot = Paper
spell-quill-slot = Quill
spell-seal-slot = Seal

## Entities
ent-KDMagicSpellTable = Spell Research Table
    .desc = A table for composing and inscribing spell word sequences.

ent-KDMagicSpellSheet = Spell Sheet
    .desc = A blank sheet prepared for inscribing a spell word sequence.

ent-KDMagicSeal = Magic Seal
    .desc = A seal used to finalize inscribed spell sheets.

ent-KDMagicSpellbook = Spellbook
    .desc = A book that can hold up to six inscribed spell sheets.

ent-KDMagicWordBookVitalis = Spell Tome: Vitalis
    .desc = A tome containing healing word sequences for this cycle.

ent-KDMagicWordBookLumen = Spell Tome: Lumen
    .desc = A tome containing light word sequences for this cycle.

ent-KDMagicWordBookAqua = Spell Tome: Aqua
    .desc = A tome containing water word sequences for this cycle.

ent-KDMagicWordBookRandom = Arcane Spell Tome
    .desc = A tome containing assorted word sequences for this cycle.
    .suffix = Random school

ent-KDMagicStoryBookTales = Old Book of Tales
    .desc = A worn book filled with stories, legends, and travel notes.

ent-KDMagicStoryBookChronicles = Wanderer's Chronicles
    .desc = A thick chronicle of journeys, rumors, and forgotten places.

ent-KDMagicStoryBookLegends = Collection of Legends
    .desc = A collection of local legends, songs, and curious anecdotes.

## Новые школы и заклинания
kd-magic-school-ignis-name = Ignis
kd-magic-school-fulgur-name = Fulgur
kd-magic-school-sylva-name = Sylva
kd-magic-school-arcana-name = Arcana
kd-word-spell-blood-purification-name = Blood Purification
kd-word-spell-cure-burn-name = Cure Burns
kd-word-spell-kd-cure-wounds-name = Cure Wounds (KD)
kd-word-spell-air-saturation-name = Air Saturation
kd-word-spell-fusion-name = Fusion
kd-word-spell-sheep-polymorph-name = Sheep Polymorph
kd-word-spell-flash-light-name = Flash
kd-word-spell-peace-ballade-name = Peace Ballad
kd-word-spell-search-of-life-name = Life Search
kd-word-spell-kd-sphere-of-light-name = Sphere of Light (KD)
kd-word-spell-beer-creation-name = Beer Creation
kd-word-spell-freeze-name = Freeze
kd-word-spell-ice-arrow-name = Ice Arrow
kd-word-spell-ice-dagger-name = Ice Dagger
kd-word-spell-ice-shards-name = Ice Shards
kd-word-spell-kd-water-creation-name = Water Creation (KD)
kd-word-spell-fireball-name = Fireball
kd-word-spell-firewave-name = Firewave
kd-word-spell-fire-trap-name = Fire Trap
kd-word-spell-flame-creation-name = Flame Creation
kd-word-spell-heat-name = Heat
kd-word-spell-hell-ballade-name = Hell Ballad
kd-word-spell-tiefling-inner-fire-name = Tiefling Inner Fire
kd-word-spell-lightning-strike-name = Lightning Strike
kd-word-spell-lightning-strike-small-name = Small Lightning
kd-word-spell-speed-ballade-name = Speed Ballad
kd-word-spell-ent-capture-name = Ent Capture
kd-word-spell-ent-suggestion-name = Ent Suggestion
kd-word-spell-ent-sweep-name = Ent Sweep
kd-word-spell-ent-tree-name = Ent Tree
kd-word-spell-magic-armor-name = Magic Armor
kd-word-spell-magic-ballade-name = Magic Ballad
kd-word-spell-mana-consume-name = Mana Consume
kd-word-spell-mana-consume-elf-name = Elven Mana Consume
kd-word-spell-mana-gift-name = Mana Gift
kd-word-spell-mana-gift-elf-name = Elven Mana Gift
kd-word-spell-magic-splitting-name = Magic Splitting
kd-word-spell-mana-trance-name = Mana Trance
kd-word-spell-magic-vision-name = Magic Vision

## Vampiric powers
