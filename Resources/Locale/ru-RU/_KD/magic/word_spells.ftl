## Магические школы слов
kd-magic-school-vitalis-name = Виталис
kd-magic-school-lumen-name = Люмен
kd-magic-school-aqua-name = Аква

## Словесные заклинания
kd-word-spell-cure-wounds-name = Исцеление ран
kd-word-spell-cure-wounds-desc = Целительное заклинание, залечивающее раны, если слова произнесены в верной последовательности.

kd-word-spell-sphere-of-light-name = Сфера света
kd-word-spell-sphere-of-light-desc = Светящееся заклинание, создающее парящий шар света.

kd-word-spell-water-creation-name = Сотворение воды
kd-word-spell-water-creation-desc = Заклинание, формирующее воду из магии.

## Книги слов
kd-magic-word-book-header = Фолиант школы {$school}
kd-magic-word-book-header-generic = Тайный фолиант заклинаний
kd-magic-word-book-entry = {$spell}: {$words}

## Память и использование заклинаний
kd-magic-spell-need-decipher = Эти слова кажутся вам бессмысленной тарабарщиной.
kd-magic-spell-need-memory = Вам не хватает подготовки, чтобы удержать заклинание в памяти.
kd-magic-spell-must-hold-source = Источник заклинания должен быть у вас в руке.
kd-magic-spell-no-slots = Вы не можете навсегда запомнить ещё одно заклинание.
kd-magic-spell-memorized = Вы запоминаете заклинание: {$spell}.
kd-magic-spell-forgotten = Заклинание стирается из памяти: {$spell}.
kd-magic-spell-read-failed = Надпись не имеет для вас смысла.
kd-magic-spell-wrong-sequence = Неверная последовательность — надпись вспыхивает и сгорает!
kd-magic-spell-inscribed = Заклинание записано.
kd-magic-spell-sealed = Лист заклинания запечатан.
kd-magic-spell-already-sealed = Этот лист заклинания уже запечатан.
kd-magic-spell-no-inscription = На этом листе нет верной записи заклинания.
kd-magic-spell-unsealed-inscription = На листе нанесена незавершённая магическая надпись.
kd-magic-spell-examine-gibberish = Страница исписана странными, непонятными словами.
kd-magic-spell-examine-spell = Записанное заклинание: {$spell}
kd-magic-spell-examine-sealed = Надпись запечатана.
kd-magic-spell-examine-unsealed = Надпись ещё не запечатана.
kd-magic-spell-book-title = Книга заклинаний: {$school}
kd-magic-spell-sheet-name = лист заклинания ({$spell})
kd-magic-spell-sheet-desc = Лист с записанной последовательностью слов заклинания.
kd-magic-spell-sheet-sealed-desc = Запечатанный лист с записанной последовательностью слов заклинания.
kd-magic-spell-table = Стол исследования заклинаний
kd-magic-spell-table-desc = Стол для составления и записи словесных последовательностей заклинаний.
kd-magic-spellbook-name = Книга заклинаний
kd-magic-spellbook-desc = Книга, вмещающая до шести листов заклинаний.
kd-magic-seal-name = Магическая печать
kd-magic-seal-desc = Печать для закрепления записанных листов заклинаний.

## Интерфейс стола заклинаний
kd-magic-table-book = Книга
kd-magic-table-no-book = Вставьте книгу, чтобы искать слова
kd-magic-table-paper = Бумага
kd-magic-table-no-paper = Вставьте бумагу или лист
kd-magic-table-words = Карточки слов
kd-magic-table-no-words = В этом цикле нет доступных карточек слов.
kd-magic-table-word-card-tip = Добавить слово «{$word}» в последовательность
kd-magic-table-hints = Подсказки (навык «Понимание магических слов»)
kd-magic-table-no-hints = Навык не изучен — подсказок нет.
kd-magic-table-hint-line = {$spell} ({$school}): первое — {$first}; следующее — {$partial}
kd-magic-table-hint-possible = Возможно: {$spell} ({$school}) — {$first} → {$partial} → ?
kd-magic-table-no-candidates = Подходящих заклинаний нет — попробуйте другую последовательность.
kd-magic-table-history = История неверных попыток
kd-magic-table-no-history = Пока нет неверных попыток.
kd-magic-table-history-line = {$index}. {$words}
kd-magic-table-paper-index = Лист {$index}/{$total}
kd-magic-table-middle = Составление
kd-magic-table-middle-hint = Нажимайте на карточки слов, чтобы добавить их сюда. Нажмите на слово в центре, чтобы убрать.
kd-magic-table-preview = Предпросмотр бумаги
kd-magic-table-try-write = Написать и проверить
kd-magic-table-seal = Запечатать заклинание
kd-magic-table-clear = Очистить
kd-magic-table-prev = <
kd-magic-table-next = >
kd-magic-table-page = Страница {$page}/{$total}
kd-magic-table-eject = Забрать
kd-magic-table-seal-on-table = Печать на столе
kd-magic-table-seal-item = Печать
kd-magic-table-seal-hint = Перетащите или нажмите печатью по бумаге, чтобы запечатать
kd-magic-table-seal-missing = Нет печати
kd-magic-table-seal-armed = Печать готова — нажмите по бумаге
kd-magic-table-need-paper-quill = Вставьте бумагу и возьмите письменную принадлежность в руку.
kd-magic-table-arrange-first = Сначала разложите карточки слов в центре.
kd-magic-table-need-paper-seal = Вставьте бумагу и положите магическую печать на стол.
kd-magic-table-status = Книга: {$book ->
    [true] да
    *[false] нет
} | Бумага: {$paper ->
    [true] да
    *[false] нет
} | Перо в руке: {$quill ->
    [true] да
    *[false] нет
} | Печать: {$seal ->
    [true] да
    *[false] нет
}

## Слоты
spell-book-slot = Книга
spell-paper-slot = Бумага
spell-quill-slot = Перо
spell-seal-slot = Печать

## Сущности
ent-KDMagicSpellTable = Стол исследования заклинаний
    .desc = Стол для составления и записи словесных последовательностей заклинаний.

ent-KDMagicSpellSheet = Лист заклинания
    .desc = Чистый лист, подготовленный для записи словесной последовательности заклинания.

ent-KDMagicSeal = Магическая печать
    .desc = Печать для закрепления записанных листов заклинаний.

ent-KDMagicSpellbook = Книга заклинаний
    .desc = Книга, вмещающая до шести листов заклинаний.

ent-KDMagicWordBookVitalis = Фолиант заклинаний: Виталис
    .desc = Фолиант со словами целительных заклинаний этого цикла.

ent-KDMagicWordBookLumen = Фолиант заклинаний: Люмен
    .desc = Фолиант со словами заклинаний света этого цикла.

ent-KDMagicWordBookAqua = Фолиант заклинаний: Аква
    .desc = Фолиант со словами заклинаний воды этого цикла.

ent-KDMagicWordBookRandom = Тайный фолиант заклинаний
    .desc = Фолиант с разнообразными словами заклинаний этого цикла.
    .suffix = Случайная школа

ent-KDMagicStoryBookTales = Старая книга сказаний
    .desc = Потёртая книга, наполненная историями, легендами и путевыми заметками.

ent-KDMagicStoryBookChronicles = Хроники странника
    .desc = Толстая хроника путешествий, слухов и забытых мест.

ent-KDMagicStoryBookLegends = Сборник легенд
    .desc = Сборник местных легенд, песен и любопытных историй.

kd-magic-spell-stamp-text = Опечатано

## Новые школы и заклинания
kd-magic-school-ignis-name = Игнис
kd-magic-school-fulgur-name = Фульгур
kd-magic-school-sylva-name = Сильва
kd-magic-school-arcana-name = Аркана
kd-word-spell-blood-purification-name = Очищение крови
kd-word-spell-cure-burn-name = Лечение ожогов
kd-word-spell-kd-cure-wounds-name = Исцеление ран (КД)
kd-word-spell-air-saturation-name = Насыщение воздухом
kd-word-spell-fusion-name = Слияние
kd-word-spell-sheep-polymorph-name = Овечье превращение
kd-word-spell-flash-light-name = Вспышка
kd-word-spell-peace-ballade-name = Мирная баллада
kd-word-spell-search-of-life-name = Поиск жизни
kd-word-spell-kd-sphere-of-light-name = Сфера света (КД)
kd-word-spell-beer-creation-name = Сотворение пива
kd-word-spell-freeze-name = Заморозка
kd-word-spell-ice-arrow-name = Ледяная стрела
kd-word-spell-ice-dagger-name = Ледяной кинжал
kd-word-spell-ice-shards-name = Ледяные осколки
kd-word-spell-kd-water-creation-name = Сотворение воды (КД)
kd-word-spell-fireball-name = Огненный шар
kd-word-spell-firewave-name = Огненная волна
kd-word-spell-fire-trap-name = Огненная ловушка
kd-word-spell-flame-creation-name = Сотворение пламени
kd-word-spell-heat-name = Жар
kd-word-spell-hell-ballade-name = Адская баллада
kd-word-spell-tiefling-inner-fire-name = Внутренний огонь тифлинга
kd-word-spell-lightning-strike-name = Молния
kd-word-spell-lightning-strike-small-name = Малая молния
kd-word-spell-speed-ballade-name = Баллада скорости
kd-word-spell-ent-capture-name = Пленение древа
kd-word-spell-ent-suggestion-name = Внушение древа
kd-word-spell-ent-sweep-name = Разметание древа
kd-word-spell-ent-tree-name = Древесный облик
kd-word-spell-magic-armor-name = Магическая броня
kd-word-spell-magic-ballade-name = Магическая баллада
kd-word-spell-mana-consume-name = Поглощение маны
kd-word-spell-mana-consume-elf-name = Поглощение маны (эльф)
kd-word-spell-mana-gift-name = Передача маны
kd-word-spell-mana-gift-elf-name = Передача маны (эльф)
kd-word-spell-magic-splitting-name = Магическое разделение
kd-word-spell-mana-trance-name = Магический транс
kd-word-spell-magic-vision-name = Магическое зрение

