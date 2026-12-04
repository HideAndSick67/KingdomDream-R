# Vicho resources

The bundled Vicho resources are at content/_KD/Vicho/Resources and load
automatically. ASTRO_KD_RESOURCES is optional and can override the bundled
resources. The standard Space Station 14 resource setup is still required.
The original maps are in Resources/Maps/_KD/Vicho.

## Rebuilding an optional local overlay

1. Подготовьте чистую рабочую копию KingdomDream на ревизии
   `bb84097c31a1bab3c6d1712fb9aab865ca1e56c4`.
   Для базовых ресурсов используйте полную папку `Resources` Space Station 14
   из ревизии `2f4a2aad293c1e43f2a2ca673333f7dddb2b9b6d`.
2. Из корня KingdomDream-R запустите Python с установленной PyYAML:

   ```text
   python scripts/_KD/vicho_stage_overlay.py --from-checkout /path/KingdomDream /path/SS14/Resources Resources /path/private-vicho
   ```

   Выходной каталог должен быть новым и находиться вне всех репозиториев.
   Команда работает с локальными файлами и ничего не отправляет.
3. В `overlay-manifest.json` видны неразрешённые прототипы, отсутствующие
   ресурсы и подстановки старых путей. Перед запуском укажите `ASTRO_KD_RESOURCES`
   на `/path/private-vicho/Resources`, а `ASTRO_SS14_RESOURCES` на ванильную
   `Resources`. Подключение оверлея не отменяет ванильный комплект.

Оригинальные FTL из `Locale/<язык>/_KD` и `Locale/<язык>/_CE` копируются
в локальный оверлей и перечисляются в `locale_files` манифеста. Общие ванильные
каталоги этим шагом не замещаются. Манифест описывает статическую опись, а не
успешный запуск. Не все пути, заданные только в коде систем, учтены.
