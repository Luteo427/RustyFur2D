# Translation

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Translation.xml)

Перевод языка, который сопоставляет набор строк с их индивидуальными переводами.

[Translation](type-Translation.md) сопоставляет набор строк с их индивидуальными переводами, а также предоставляет удобные методы для образования множественного числа.
[Translation](type-Translation.md) состоит из сообщений. Сообщение идентифицируется по его контексту и непереведенной строке. В отличие от [gettext](https://www.gnu.org/software/gettext/), использование пустой контекстной строки в Godot означает отсутствие использования какого-либо контекста.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Internationalizing games](../manual/tutorials/i18n/internationalizing_games.html)
- [Localization using gettext](../manual/tutorials/i18n/localization_using_gettext.html)
- [Locales](../manual/tutorials/i18n/locales.html)

## Методы

<a id="entry-59bfd15efb4c65"></a>

### `_get_message(src_message: StringName, context: StringName) → StringName`

Модификаторы `virtual const`

Виртуальный метод для переопределения `get_message`.

<a id="entry-e460f4b47a5989"></a>

### `_get_plural_message(src_message: StringName, src_plural_message: StringName, n: int, context: StringName) → StringName`

Модификаторы `virtual const`

Виртуальный метод для переопределения `get_plural_message`.

<a id="entry-9ad4164cb24ecd"></a>

### `add_message(src_message: StringName, xlated_message: StringName, context: StringName = &"") → void`

[translation.cpp, строка 146](../source/core/9d8def4d07e1ef.html#f6)

Добавляет сообщение, если оно отсутствует, а затем его перевод.
Дополнительный контекст может использоваться для указания контекста перевода или дифференциации многозначных слов.

<a id="entry-d27931b77f89b9"></a>

### `add_plural_message(src_message: StringName, xlated_messages: PackedStringArray, context: StringName = &"") → void`

[translation.cpp, строка 151](../source/core/9d8def4d07e1ef.html#f7)

Добавляет сообщение, содержащее перевод во множественном числе, если он отсутствует, а затем его перевод.
Дополнительный контекст может использоваться для указания контекста перевода или различения многозначных слов.

<a id="entry-64df2ee70b5b34"></a>

### `erase_message(src_message: StringName, context: StringName = &"") → void`

[translation.cpp, строка 197](../source/core/9d8def4d07e1ef.html#f10)

Стереть сообщение.

<a id="entry-cf65bde79dfdb1"></a>

### `get_message(src_message: StringName, context: StringName = &"") → StringName`

[translation.cpp, строка 164](../source/core/9d8def4d07e1ef.html#f8)

Модификаторы `const`

Возвращает перевод сообщения.

<a id="entry-d55cf23a3ac533"></a>

### `get_message_count() → int`

[translation.cpp, строка 212](../source/core/9d8def4d07e1ef.html#f12)

Модификаторы `const`

Возвращает количество существующих сообщений.

<a id="entry-fa0a6f98a073a7"></a>

### `get_message_list() → PackedStringArray`

[translation.cpp, строка 201](../source/core/9d8def4d07e1ef.html#f11)

Модификаторы `const`

Возвращает ключи всех сообщений, то есть контекст и непереведенные строки каждого сообщения.
**Примечание:** Если сообщение не использует контекст, соответствующим элементом является непереведенная строка. В противном случае соответствующим элементом является контекст и непереведенная строка, разделенные символом EOT (`U+0004`). Это сделано в целях совместимости.


```
for key in translation.get_message_list():
	var p = key.find("\u0004")
	if p == -1:
		var untranslated = key
		print("Message %s" % untranslated)
	else:
		var context = key.substr(0, p)
		var untranslated = key.substr(p + 1)
		print("Message %s with context %s" % [untranslated, context])
```

<a id="entry-3aeb2be200472c"></a>

### `get_plural_message(src_message: StringName, src_plural_message: StringName, n: int, context: StringName = &"") → StringName`

[translation.cpp, строка 179](../source/core/9d8def4d07e1ef.html#f9)

Модификаторы `const`

Возвращает перевод сообщения, содержащего формы множественного числа.
Число `n` — это количество объектов множественного числа. Оно будет использоваться системой перевода для выбора правильной формы множественного числа для выбранного языка.
**Примечание:** Множественное число поддерживается только в [переводах на основе GetText (PO)](../manual/tutorials/i18n/localization_using_gettext.html), но не в CSV-файлах.

<a id="entry-1b38b9ca7ac15b"></a>

### `get_translated_message_list() → PackedStringArray`

[translation.cpp, строка 127](../source/core/9d8def4d07e1ef.html#f4)

Модификаторы `const`

Возвращает все переведенные строки.

## Свойства

<a id="entry-2090445d39c571"></a>

### `locale`

Тип `String` · Запись `set_locale` · Чтение `get_locale` · По умолчанию `"en"`

Локаль перевода.

<a id="entry-cf2795b3a3a1cc"></a>

### `plural_rules_override`

Тип `String` · Запись `set_plural_rules_override` · Чтение `get_plural_rules_override` · По умолчанию `""`

Строка правил множественного числа для применения. См. [GNU gettext](https://www.gnu.org/software/gettext/manual/html_node/Plural-forms.html) для примеров и дополнительной информации.
Если строка пустая или недействительная, используются правила множественного числа по умолчанию из `TranslationServer.get_plural_rules`. В качестве запасного варианта используются правила множественного числа английского языка.

## Дополнительные методы в дампе Windows

<a id="entry-7c59c11314acea"></a>

### `set_locale(locale: String) → void`

[translation.cpp, строка 137](../source/core/9d8def4d07e1ef.html#f5)

Записывает значение свойства `locale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-35b4d6ee18a8de"></a>

### `get_locale() → String`

[translation.h, строка 82](../source/core/f1c29c7f9059f3.html#f3)

Возвращает значение свойства `locale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c0a881002ef286"></a>

### `set_plural_rules_override(rules: String) → void`

[translation.cpp, строка 242](../source/core/9d8def4d07e1ef.html#f14)

Записывает значение свойства `plural_rules_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9847fc29917938"></a>

### `get_plural_rules_override() → String`

[translation.cpp, строка 250](../source/core/9d8def4d07e1ef.html#f15)

Возвращает значение свойства `plural_rules_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/string/translation.cpp](../source/core/9d8def4d07e1ef.html)
- [core/string/translation.h](../source/core/f1c29c7f9059f3.html)
