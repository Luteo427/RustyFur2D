# TranslationDomain

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TranslationDomain.xml)

Автономная коллекция ресурсов [Translation](type-Translation.md).

[TranslationDomain](type-TranslationDomain.md) — это самостоятельная коллекция ресурсов [Translation](type-Translation.md). Переводы можно добавлять или удалять из нее.
Если вы работаете с основным доменом перевода, удобнее использовать методы обертывания на [TranslationServer](type-TranslationServer.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-eed50ea4f1a45c"></a>

### `add_translation(translation: Translation) → void`

[translation_domain.cpp, строка 276](../source/core/58736ef85c9c63.html#f11)

Добавляет перевод.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[translation_domain.cpp, строка 285](../source/core/58736ef85c9c63.html#f13)

Удаляет все переводы.

<a id="entry-b49254489a3b56"></a>

### `find_translations(locale: String, exact: bool) → Translation[]`

[translation_domain.cpp, строка 293](../source/core/58736ef85c9c63.html#f15)

Модификаторы `const`

Возвращает экземпляры [Translation](type-Translation.md), соответствующие `locale` (см. `TranslationServer.compare_locales`). Если `exact` равно `true`, будут возвращены только экземпляры, локаль которых точно совпадает с `locale`.

<a id="entry-c6a54b7faf883d"></a>

### `get_locale_override() → String`

[translation_domain.cpp, строка 393](../source/core/58736ef85c9c63.html#f22)

Модификаторы `const`

Возвращает переопределение локали домена. Возвращает пустую строку, если переопределение локали отключено.

<a id="entry-44b299c107582b"></a>

### `get_translation_object(locale: String) → Translation`

[translation_domain.cpp, строка 258](../source/core/58736ef85c9c63.html#f10)

Модификаторы `const`

Возвращает экземпляр [Translation](type-Translation.md), который лучше всего соответствует `locale`. Возвращает `null`, если совпадений нет.

**deprecated** Вместо этого используйте `find_translations`.

<a id="entry-f9e45a956a878a"></a>

### `get_translations() → Translation[]`

[translation_domain.cpp, строка 289](../source/core/58736ef85c9c63.html#f14)

Модификаторы `const`

Возвращает все доступные экземпляры [Translation](type-Translation.md), добавленные методом `add_translation`.

<a id="entry-b9b1b9ffb0c956"></a>

### `has_translation(translation: Translation) → bool`

[translation_domain.cpp, строка 311](../source/core/58736ef85c9c63.html#f16)

Модификаторы `const`

Возвращает `true`, если этот домен перевода содержит заданный `translation`.

<a id="entry-fb10cb5167df37"></a>

### `has_translation_for_locale(locale: String, exact: bool) → bool`

[translation_domain.cpp, строка 315](../source/core/58736ef85c9c63.html#f17)

Модификаторы `const`

Возвращает `true`, если есть экземпляры [Translation](type-Translation.md), соответствующие `locale` (см. `TranslationServer.compare_locales`). Если `exact` равно `true`, рассматриваются только экземпляры, локаль которых точно совпадает с `locale`.

<a id="entry-60adf9441bf73f"></a>

### `pseudolocalize(message: StringName) → StringName`

[translation_domain.cpp, строка 481](../source/core/58736ef85c9c63.html#f44)

Модификаторы `const`

Возвращает псевдолокализованную строку на основе переданного `message`.

<a id="entry-b073ffaf6a3c95"></a>

### `remove_translation(translation: Translation) → void`

[translation_domain.cpp, строка 281](../source/core/58736ef85c9c63.html#f12)

Удаляет указанный перевод.

<a id="entry-5949e7fe435253"></a>

### `set_locale_override(locale: String) → void`

[translation_domain.cpp, строка 397](../source/core/58736ef85c9c63.html#f23)

Устанавливает переопределение локали домена.
Если `locale` — пустая строка, переопределение локали отключено. В противном случае `locale` будет стандартизирован для соответствия известным локалям (например, `en-US` будет соответствовать `en_US`).
**Примечание:** Вызов этого метода не обновляет автоматически тексты в дереве сцены. Пожалуйста, вручную распространите сигнал `MainLoop.NOTIFICATION_TRANSLATION_CHANGED`.

<a id="entry-16b09956ec47a5"></a>

### `translate(message: StringName, context: StringName = &"") → StringName`

[translation_domain.cpp, строка 352](../source/core/58736ef85c9c63.html#f20)

Модификаторы `const`

Возвращает перевод текущего языка для указанного сообщения и контекста.

<a id="entry-876e73def350d2"></a>

### `translate_plural(message: StringName, message_plural: StringName, n: int, context: StringName = &"") → StringName`

[translation_domain.cpp, строка 371](../source/core/58736ef85c9c63.html#f21)

Модификаторы `const`

Возвращает перевод текущей локали для указанного сообщения, сообщения во множественном числе и контекста.
Число `n` — это число или количество объекта во множественном числе. Оно будет использоваться для того, чтобы направлять систему перевода для извлечения правильной формы множественного числа для выбранного языка.

## Свойства

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `is_enabled` · По умолчанию `true`

Если `true`, перевод включен. В противном случае `translate` и `translate_plural` вернут входящее сообщение без изменений независимо от текущей локали.

<a id="entry-d366128008adc7"></a>

### `pseudolocalization_accents_enabled`

Тип `bool` · Запись `set_pseudolocalization_accents_enabled` · Чтение `is_pseudolocalization_accents_enabled` · По умолчанию `true`

Замените все символы на их акцентированные варианты во время псевдолокализации.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-8b6d580a7d156f"></a>

### `pseudolocalization_double_vowels_enabled`

Тип `bool` · Запись `set_pseudolocalization_double_vowels_enabled` · Чтение `is_pseudolocalization_double_vowels_enabled` · По умолчанию `false`

Двойные гласные в строках во время псевдолокализации для имитации удлинения текста из-за локализации.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-ad2bc7855982c0"></a>

### `pseudolocalization_enabled`

Тип `bool` · Запись `set_pseudolocalization_enabled` · Чтение `is_pseudolocalization_enabled` · По умолчанию `false`

Если `true`, включает псевдолокализацию для проекта. Это можно использовать для обнаружения непереводимых строк или проблем с макетом, которые могут возникнуть после локализации проекта на языки, имеющие более длинные строки, чем исходный язык.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как вы закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-b819affce8efc5"></a>

### `pseudolocalization_expansion_ratio`

Тип `float` · Запись `set_pseudolocalization_expansion_ratio` · Чтение `get_pseudolocalization_expansion_ratio` · По умолчанию `0.0`

Коэффициент расширения для использования во время псевдолокализации. Значение `0.3` достаточно для большинства практических целей и увеличит длину каждой строки на 30%.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-6f48a756413ea3"></a>

### `pseudolocalization_fake_bidi_enabled`

Тип `bool` · Запись `set_pseudolocalization_fake_bidi_enabled` · Чтение `is_pseudolocalization_fake_bidi_enabled` · По умолчанию `false`

Если `true`, эмулировать двунаправленный (справа налево) текст при включенной псевдолокализации. Это можно использовать для выявления проблем с макетом RTL и зеркалированием пользовательского интерфейса, которые возникнут, если проект локализован на языки RTL, такие как арабский или иврит.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-6775ab60ab239b"></a>

### `pseudolocalization_override_enabled`

Тип `bool` · Запись `set_pseudolocalization_override_enabled` · Чтение `is_pseudolocalization_override_enabled` · По умолчанию `false`

Замените все символы в строке на `*`. Полезно для поиска нелокализуемых строк.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-5e622b41d54e26"></a>

### `pseudolocalization_prefix`

Тип `String` · Запись `set_pseudolocalization_prefix` · Чтение `get_pseudolocalization_prefix` · По умолчанию `"["`

Префикс, который будет добавлен к псевдолокализованной строке.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как вы закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-d627cf737191ad"></a>

### `pseudolocalization_skip_placeholders_enabled`

Тип `bool` · Запись `set_pseudolocalization_skip_placeholders_enabled` · Чтение `is_pseudolocalization_skip_placeholders_enabled` · По умолчанию `true`

Пропустить заполнители для форматирования строк, например `%s` или `%f` во время псевдолокализации. Полезно для определения строк, которым требуются дополнительные управляющие символы для правильного отображения.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как закончите изменять параметры, связанные с псевдолокализацией.

<a id="entry-ccc8b0b8668633"></a>

### `pseudolocalization_suffix`

Тип `String` · Запись `set_pseudolocalization_suffix` · Чтение `get_pseudolocalization_suffix` · По умолчанию `"]"`

Суффикс, который будет добавлен к псевдолокализованной строке.
**Примечание:** Обновление этого свойства не приводит к автоматическому обновлению текстов в дереве сцены. Пожалуйста, вручную распространите уведомление `MainLoop.NOTIFICATION_TRANSLATION_CHANGED` после того, как вы закончите изменять параметры, связанные с псевдолокализацией.

## Дополнительные методы в дампе Windows

<a id="entry-30a51c8608daad"></a>

### `is_enabled() → bool`

[translation_domain.cpp, строка 401](../source/core/58736ef85c9c63.html#f24)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 405](../source/core/58736ef85c9c63.html#f25)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0242971c2cf30d"></a>

### `is_pseudolocalization_enabled() → bool`

[translation_domain.cpp, строка 409](../source/core/58736ef85c9c63.html#f26)

Возвращает значение свойства `pseudolocalization_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8dff05f821f598"></a>

### `set_pseudolocalization_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 413](../source/core/58736ef85c9c63.html#f27)

Записывает значение свойства `pseudolocalization_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-77bc6ede82050b"></a>

### `is_pseudolocalization_accents_enabled() → bool`

[translation_domain.cpp, строка 417](../source/core/58736ef85c9c63.html#f28)

Возвращает значение свойства `pseudolocalization_accents_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-69fcf77e5a8e87"></a>

### `set_pseudolocalization_accents_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 421](../source/core/58736ef85c9c63.html#f29)

Записывает значение свойства `pseudolocalization_accents_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8d1b4f150acc4f"></a>

### `is_pseudolocalization_double_vowels_enabled() → bool`

[translation_domain.cpp, строка 425](../source/core/58736ef85c9c63.html#f30)

Возвращает значение свойства `pseudolocalization_double_vowels_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-402d03df5650ed"></a>

### `set_pseudolocalization_double_vowels_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 429](../source/core/58736ef85c9c63.html#f31)

Записывает значение свойства `pseudolocalization_double_vowels_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e0f6b979a8b75"></a>

### `is_pseudolocalization_fake_bidi_enabled() → bool`

[translation_domain.cpp, строка 433](../source/core/58736ef85c9c63.html#f32)

Возвращает значение свойства `pseudolocalization_fake_bidi_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0d38018b724920"></a>

### `set_pseudolocalization_fake_bidi_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 437](../source/core/58736ef85c9c63.html#f33)

Записывает значение свойства `pseudolocalization_fake_bidi_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c9b6f759d7e851"></a>

### `is_pseudolocalization_override_enabled() → bool`

[translation_domain.cpp, строка 441](../source/core/58736ef85c9c63.html#f34)

Возвращает значение свойства `pseudolocalization_override_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9383ebe93b0f5b"></a>

### `set_pseudolocalization_override_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 445](../source/core/58736ef85c9c63.html#f35)

Записывает значение свойства `pseudolocalization_override_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2597a8d8b7a508"></a>

### `is_pseudolocalization_skip_placeholders_enabled() → bool`

[translation_domain.cpp, строка 449](../source/core/58736ef85c9c63.html#f36)

Возвращает значение свойства `pseudolocalization_skip_placeholders_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ae19c410b01e1"></a>

### `set_pseudolocalization_skip_placeholders_enabled(enabled: bool) → void`

[translation_domain.cpp, строка 453](../source/core/58736ef85c9c63.html#f37)

Записывает значение свойства `pseudolocalization_skip_placeholders_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1482171f4e281a"></a>

### `get_pseudolocalization_expansion_ratio() → float`

[translation_domain.cpp, строка 457](../source/core/58736ef85c9c63.html#f38)

Возвращает значение свойства `pseudolocalization_expansion_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f7325ef8651916"></a>

### `set_pseudolocalization_expansion_ratio(ratio: float) → void`

[translation_domain.cpp, строка 461](../source/core/58736ef85c9c63.html#f39)

Записывает значение свойства `pseudolocalization_expansion_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-536dcf01065e6f"></a>

### `get_pseudolocalization_prefix() → String`

[translation_domain.cpp, строка 465](../source/core/58736ef85c9c63.html#f40)

Возвращает значение свойства `pseudolocalization_prefix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fd7eabe8f65fbb"></a>

### `set_pseudolocalization_prefix(prefix: String) → void`

[translation_domain.cpp, строка 469](../source/core/58736ef85c9c63.html#f41)

Записывает значение свойства `pseudolocalization_prefix`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-68fc1070c9cb73"></a>

### `get_pseudolocalization_suffix() → String`

[translation_domain.cpp, строка 473](../source/core/58736ef85c9c63.html#f42)

Возвращает значение свойства `pseudolocalization_suffix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-13221d3e94c7c9"></a>

### `set_pseudolocalization_suffix(suffix: String) → void`

[translation_domain.cpp, строка 477](../source/core/58736ef85c9c63.html#f43)

Записывает значение свойства `pseudolocalization_suffix`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [core/string/translation_domain.cpp](../source/core/58736ef85c9c63.html)
