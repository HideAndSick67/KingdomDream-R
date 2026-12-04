# © _KD by PvrG
# ── Система зачарований ───────────────────────────────────────────────────────

# Заголовок осмотра
kd-enchant-examine-header = [color=gold]Зачарования:[/color]

# Метки триггеров (используются при осмотре)
kd-enchant-trigger-onequip = при ношении
kd-enchant-trigger-ininventory = в инвентаре
kd-enchant-trigger-inhand = в руке
kd-enchant-trigger-onactivate = при активации
kd-enchant-trigger-onactivateonce = при первой активации
kd-enchant-trigger-permanent = постоянно

# Описания эффектов
kd-enchant-mana-regen-desc = Регенерация маны: { $value }/сек
kd-enchant-health-regen-desc = Регенерация здоровья: { $value }/сек
kd-enchant-stamina-regen-desc = Регенерация выносливости: { $value }/сек
kd-enchant-speed-desc = Скорость передвижения: { $value }
kd-enchant-max-health-desc = Макс. здоровье: { $value }
kd-enchant-attack-speed-desc = Скорость атаки: { $value }
kd-enchant-ignite-desc = Зажигание: цель начинает гореть при ударе (+{ $value } стк. огня)
kd-enchant-undead-bane-desc = Бич нежити: нежить (вампиры, зомби) вспыхивает при ударе, клике по предмету или взятии в руки (+{ $value } стк. огня)
kd-enchant-bonus-damage-desc = Бонусный урон ({ $type }): +{ $value }
kd-enchant-skill-points-desc = Даёт { $value } очков навыков ({ $type })

# Сообщения активации
kd-enchant-activated-once = Зачарование активировалось и израсходовалось!

# UI стола зачарований / всплывающие сообщения
kd-enchant-table-apply = Зачаровать
kd-enchant-table-no-item = Сначала положите предмет в слот зачарования.
kd-enchant-table-cant-apply = Невозможно применить зачарование: требования не выполнены или достигнут лимит.
kd-enchant-table-success = Зачарование успешно применено!
kd-enchant-table-no-skill = Вам необходимо изучить навык «Чародей» для использования этого стола.

kd-enchant-table-slot-item = Стол зачарований
kd-enchant-table-slot-resource = Кристалл
kd-enchant-table-crystal-count = Кристаллов: { $count }

# Панель описания рецепта
kd-enchant-table-value-range = Диапазон значений: { $min } – { $max }
kd-enchant-table-requirements = Требования:

# Категории рецептов
kd-enchant-category-offensive = Наступательное
kd-enchant-category-defensive = Защитное
kd-enchant-category-utility = Вспомогательное
kd-enchant-category-enchantmentoffensive = Атакующие зачарования
kd-enchant-category-enchantmentdefensive = Защитные зачарования
kd-enchant-category-enchantmentutility = Вспомогательные зачарования

# Тома знаний (Книги зачарования)
ent-KDTomePeacefulMagic = том мирной магии
    .desc = Таинственный фолиант, излучающий спокойную энергию. Дарует 1 очко навыка «Мирная магия» при прочтении.

ent-KDTomeHarmfulMagic = том боевой магии
    .desc = Темный гримуар, нашептывающий разрушительные заклинания. Дарует 1 очко навыка «Боевая магия» при прочтении.

ent-KDTomeAthletic = том атлетики
    .desc = Тяжелая книга, содержащая секреты тренировок и выносливости. Дарует 1 очко навыка «Атлетика» при прочтении.

ent-KDTomeCraftsmanship = том ремесла
    .desc = Пыльный фолиант, содержащий чертежи и схемы великих мастеров. Дарует 1 очко навыка «Ремесло» при прочтении.

ent-KDTomeMemory = том воспоминаний
    .desc = Потертый дневник, вызывающий из памяти давно забытый опыт. Дарует 1 очко навыка «Воспоминания» при прочтении.

ent-KDTomeBlood = том крови
    .desc = Багровый гримуар, пульсирующий жизненной эссенцией. Дарует 1 очко навыка «Кровь» при прочтении.

ent-KDTomeElfMagic = том эльфийской магии
    .desc = Книга, украшенная серебряными листьями и хранящая секреты природы. Дарует 1 очко навыка «Эльфийская магия» при прочтении.

ent-KDTomeSorcerer = книга чародея
    .desc = Древний гримуар, пульсирующий тайной энергией. Дарует 1 очко навыка «Чародей» при прочтении.

ent-KDTomeEducation = том образования
    .desc = Учебный фолиант, полный фундаментальных знаний. Дарует 1 очко навыка «Образование» при прочтении.
