# TranslationServer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TranslationServer.xml)

Сервер, отвечающий за языковые переводы.

Сервер переводов — это API-бэкэнд, который управляет всеми языковыми переводами.
Переводы хранятся в [TranslationDomain](type-TranslationDomain.md), к которым можно получить доступ по имени. Наиболее часто используемый домен перевода — это основной домен перевода. Он всегда существует и к нему можно получить доступ с помощью пустого [StringName](type-StringName.md). Сервер переводов предоставляет методы-обертки для прямого доступа к основному домену перевода без необходимости предварительного извлечения домена перевода. Пользовательские домены перевода в основном предназначены для расширенных применений, таких как плагины редактора. Имена, начинающиеся с `godot.`, зарезервированы для внутренних компонентов движка.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Internationalizing games](../manual/tutorials/i18n/internationalizing_games.html)
- [Locales](../manual/tutorials/i18n/locales.html)

## Методы

<a id="entry-eed50ea4f1a45c"></a>

### `add_translation(translation: Translation) → void`

[translation_server.cpp, строка 524](../source/core/989fdc04e0d6e8.html#f22)

Добавляет перевод в основной домен перевода.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[translation_server.cpp, строка 554](../source/core/989fdc04e0d6e8.html#f29)

Удаляет все переводы из основного домена перевода.

<a id="entry-506bc3127f07f5"></a>

### `compare_locales(locale_a: String, locale_b: String) → int`

[translation_server.cpp, строка 321](../source/core/989fdc04e0d6e8.html#f7)

Модификаторы `const`

Сравнивает две локализации и возвращает оценку сходства между `0` (нет совпадения) и `10` (полное совпадение).

<a id="entry-b49254489a3b56"></a>

### `find_translations(locale: String, exact: bool) → Translation[]`

[translation_server.cpp, строка 542](../source/core/989fdc04e0d6e8.html#f26)

Модификаторы `const`

Возвращает экземпляры [Translation](type-Translation.md) в основной области перевода, которые соответствуют `locale` (см. `compare_locales`). Если `exact` равно `true`, будут возвращены только экземпляры, локаль которых точно совпадает с `locale`.

<a id="entry-d18abab96001cf"></a>

### `format_number(number: String, locale: String) → String`

[translation_server.cpp, строка 257](../source/core/989fdc04e0d6e8.html#f3)

Модификаторы `const`

Преобразует число из западного арабского (0..9) в систему счисления, используемую в заданной `locale`.

<a id="entry-f212d91089f77f"></a>

### `get_all_countries() → PackedStringArray`

[translation_server.cpp, строка 463](../source/core/989fdc04e0d6e8.html#f14)

Модификаторы `const`

Возвращает массив известных кодов стран.

<a id="entry-585b1f859923e8"></a>

### `get_all_languages() → PackedStringArray`

[translation_server.cpp, строка 427](../source/core/989fdc04e0d6e8.html#f10)

Модификаторы `const`

Возвращает массив известных кодов языков.

<a id="entry-5fd4567700ade6"></a>

### `get_all_scripts() → PackedStringArray`

[translation_server.cpp, строка 445](../source/core/989fdc04e0d6e8.html#f12)

Модификаторы `const`

Возвращает массив известных кодов скриптов.

<a id="entry-72f62a0f66dba8"></a>

### `get_country_name(country: String) → String`

[translation_server.cpp, строка 473](../source/core/989fdc04e0d6e8.html#f15)

Модификаторы `const`

Возвращает читаемое название страны для кода `country`.

<a id="entry-a5903ed0c703c8"></a>

### `get_language_name(language: String) → String`

[translation_server.cpp, строка 437](../source/core/989fdc04e0d6e8.html#f11)

Модификаторы `const`

Возвращает читаемое название языка для кода `language`.

<a id="entry-53eadfffab91f5"></a>

### `get_loaded_locales() → PackedStringArray`

[translation_server.cpp, строка 520](../source/core/989fdc04e0d6e8.html#f21)

Модификаторы `const`

Возвращает массив всех загруженных локалей проекта.

<a id="entry-f4a7aaca23237a"></a>

### `get_locale() → String`

[translation_server.cpp, строка 497](../source/core/989fdc04e0d6e8.html#f17)

Модификаторы `const`

Возвращает текущую локаль проекта.
См. также `OS.get_locale` и `OS.get_locale_language` для запроса локали пользовательской системы.

<a id="entry-ce8bb82d0dfb97"></a>

### `get_locale_name(locale: String) → String`

[translation_server.cpp, строка 379](../source/core/989fdc04e0d6e8.html#f8)

Модификаторы `const`

Возвращает язык локали и его вариант (например, `"en_US"` вернет `"Английский (США)"`).

<a id="entry-f4f02494c814e2"></a>

### `get_or_add_domain(domain: StringName) → TranslationDomain`

[translation_server.cpp, строка 573](../source/core/989fdc04e0d6e8.html#f33)

Возвращает домен перевода с указанным именем. Пустой домен перевода будет создан и добавлен, если он не существует.

<a id="entry-c63809f42599df"></a>

### `get_percent_sign(locale: String) → String`

[translation_server.cpp, строка 307](../source/core/989fdc04e0d6e8.html#f5)

Модификаторы `const`

Возвращает знак процента, используемый в заданной локали `locale`.

<a id="entry-e51ead3cc0ae19"></a>

### `get_plural_rules(locale: String) → String`

[translation_server.cpp, строка 407](../source/core/989fdc04e0d6e8.html#f9)

Модификаторы `const`

Возвращает правила множественного числа по умолчанию для `locale`.

<a id="entry-fad9f52bd0055b"></a>

### `get_script_name(script: String) → String`

[translation_server.cpp, строка 455](../source/core/989fdc04e0d6e8.html#f13)

Модификаторы `const`

Возвращает читаемое имя скрипта для кода `script`.

<a id="entry-d998075be0f801"></a>

### `get_tool_locale() → String`

[translation_server.cpp, строка 620](../source/core/989fdc04e0d6e8.html#f36)

Возвращает текущую локаль редактора.
**Примечание:** При вызове из экспортированного проекта возвращает то же значение, что и `get_locale`.

<a id="entry-44b299c107582b"></a>

### `get_translation_object(locale: String) → Translation`

[translation_server.cpp, строка 533](../source/core/989fdc04e0d6e8.html#f24)

Возвращает экземпляр [Translation](type-Translation.md), который лучше всего соответствует `locale` в основном домене перевода. Возвращает `null`, если совпадений нет.

**deprecated** Вместо этого используйте `find_translations`.

<a id="entry-f9e45a956a878a"></a>

### `get_translations() → Translation[]`

[translation_server.cpp, строка 538](../source/core/989fdc04e0d6e8.html#f25)

Модификаторы `const`

Возвращает все доступные экземпляры [Translation](type-Translation.md) в основной области перевода, добавленные методом `add_translation`.

<a id="entry-1758b72d7f0e94"></a>

### `has_domain(domain: StringName) → bool`

[translation_server.cpp, строка 566](../source/core/989fdc04e0d6e8.html#f32)

Модификаторы `const`

Возвращает `true`, если домен перевода с указанным именем существует.

<a id="entry-b9b1b9ffb0c956"></a>

### `has_translation(translation: Translation) → bool`

[translation_server.cpp, строка 546](../source/core/989fdc04e0d6e8.html#f27)

Модификаторы `const`

Возвращает `true`, если основной домен перевода содержит заданный `translation`.

<a id="entry-fb10cb5167df37"></a>

### `has_translation_for_locale(locale: String, exact: bool) → bool`

[translation_server.cpp, строка 550](../source/core/989fdc04e0d6e8.html#f28)

Модификаторы `const`

Возвращает `true`, если в основной области перевода есть экземпляры [Translation](type-Translation.md), соответствующие `locale` (см. `compare_locales`). Если `exact` равно `true`, рассматриваются только экземпляры, локаль которых точно равна `locale`.

<a id="entry-c18efdbba9fe8f"></a>

### `parse_number(number: String, locale: String) → String`

[translation_server.cpp, строка 280](../source/core/989fdc04e0d6e8.html#f4)

Модификаторы `const`

Преобразует `number` из системы счисления, используемой в заданной `locale`, в западный арабский язык (0..9).

<a id="entry-60adf9441bf73f"></a>

### `pseudolocalize(message: StringName) → StringName`

[translation_server.cpp, строка 677](../source/core/989fdc04e0d6e8.html#f40)

Модификаторы `const`

Возвращает псевдолокализованную строку на основе переданного `message`.
**Примечание:** Этот метод всегда использует основной домен перевода.

<a id="entry-ec5295bdda28df"></a>

### `reload_pseudolocalization() → void`

[translation_server.cpp, строка 660](../source/core/989fdc04e0d6e8.html#f39)

Повторно анализирует параметры псевдолокализации и перезагружает перевод для основного домена перевода.

<a id="entry-4f32cd9d6a0905"></a>

### `remove_domain(domain: StringName) → void`

[translation_server.cpp, строка 589](../source/core/989fdc04e0d6e8.html#f34)

Удаляет домен перевода с указанным именем.
**Примечание:** Попытка удалить основной домен перевода является ошибкой.

<a id="entry-b073ffaf6a3c95"></a>

### `remove_translation(translation: Translation) → void`

[translation_server.cpp, строка 528](../source/core/989fdc04e0d6e8.html#f23)

Удаляет указанный перевод из основного домена перевода.

<a id="entry-afc066468cd302"></a>

### `set_locale(locale: String) → void`

[translation_server.cpp, строка 481](../source/core/989fdc04e0d6e8.html#f16)

Устанавливает локаль проекта. Строка `locale` будет стандартизирована для соответствия известным локалям (например, `en-US` будет соответствовать `en_US`).
Если переводы были загружены заранее для новой локали, они будут применены.

<a id="entry-87da78682738af"></a>

### `standardize_locale(locale: String, add_defaults: bool = false) → String`

[translation_server.cpp, строка 317](../source/core/989fdc04e0d6e8.html#f6)

Модификаторы `const`

Возвращает строку `locale`, стандартизированную для соответствия известным локалям (например, `en-US` будет соответствовать `en_US`). Если `add_defaults` равно `true`, локаль может иметь добавленный сценарий или страну по умолчанию.

<a id="entry-16b09956ec47a5"></a>

### `translate(message: StringName, context: StringName = &"") → StringName`

[translation_server.cpp, строка 558](../source/core/989fdc04e0d6e8.html#f30)

Модификаторы `const`

Возвращает перевод текущего языка для указанного сообщения и контекста.
**Примечание:** Этот метод всегда использует основной домен перевода.

<a id="entry-3b7e6caf937ac6"></a>

### `translate_plural(message: StringName, plural_message: StringName, n: int, context: StringName = &"") → StringName`

[translation_server.cpp, строка 562](../source/core/989fdc04e0d6e8.html#f31)

Модификаторы `const`

Возвращает перевод текущего языка для указанного сообщения, сообщения во множественном числе и контекста.
Число `n` — это число или количество объектов во множественном числе. Оно будет использоваться для того, чтобы система перевода выбрала правильную форму множественного числа для выбранного языка.
**Примечание:** Этот метод всегда использует основной домен перевода.

## Свойства

<a id="entry-ad2bc7855982c0"></a>

### `pseudolocalization_enabled`

Тип `bool` · Запись `set_pseudolocalization_enabled` · Чтение `is_pseudolocalization_enabled` · По умолчанию `false`

Если `true`, включает использование псевдолокализации на основном домене перевода. Подробности см. в `ProjectSettings.internationalization/pseudolocalization/use_pseudolocalization`.

## Дополнительные методы в дампе Windows

<a id="entry-0242971c2cf30d"></a>

### `is_pseudolocalization_enabled() → bool`

[translation_server.cpp, строка 646](../source/core/989fdc04e0d6e8.html#f37)

Возвращает значение свойства `pseudolocalization_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8dff05f821f598"></a>

### `set_pseudolocalization_enabled(enabled: bool) → void`

[translation_server.cpp, строка 650](../source/core/989fdc04e0d6e8.html#f38)

Записывает значение свойства `pseudolocalization_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [core/string/translation_server.compat.inc](../source/core/46924e33190a0b.html)
- [core/string/translation_server.cpp](../source/core/989fdc04e0d6e8.html)
- [core/string/translation_server.h](../source/core/1cad2e750df8fb.html)
