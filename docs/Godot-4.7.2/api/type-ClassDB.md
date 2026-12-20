# ClassDB

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ClassDB.xml)

Хранилище информации о классах.

Предоставляет доступ к метаданным, хранящимся для каждого доступного класса движка.
**Примечание:** Классы, определённые скриптом с `class_name`, не являются частью [ClassDB](type-ClassDB.md), поэтому они не будут возвращать данные рефлексии, такие как список методов или свойств. Однако классы, определённые [GDExtension](type-GDExtension.md), *являются* частью [ClassDB](type-ClassDB.md), поэтому они будут возвращать данные рефлексии.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-8ecf737ac9b926"></a>

### `can_instantiate(class: StringName) → bool`

[core_bind.cpp, строка 1607](../source/core/4d5744a7510ae3.html#f187) · [class_db.cpp, строка 842](../source/core/685d5eb25bcc42.html#f51)

Модификаторы `const`

Возвращает `true`, если объекты могут быть созданы из указанного `class`, в противном случае возвращает `false`.

<a id="entry-e6192401eda056"></a>

### `class_call_static(class: StringName, method: StringName) → Variant`

[core_bind.cpp, строка 1722](../source/core/4d5744a7510ae3.html#f202)

Модификаторы `vararg`

Вызывает статический метод класса.

<a id="entry-a54d321f23019d"></a>

### `class_exists(class: StringName) → bool`

[core_bind.cpp, строка 1599](../source/core/4d5744a7510ae3.html#f185) · [class_db.cpp, строка 525](../source/core/685d5eb25bcc42.html#f38)

Модификаторы `const`

Возвращает, доступен ли указанный `class` или нет.

<a id="entry-8c08d0e8437d8e"></a>

### `class_get_api_type(class: StringName) → int`

[core_bind.cpp, строка 1625](../source/core/4d5744a7510ae3.html#f189)

Модификаторы `const`

Перечисление результата `ClassDB.APIType`

Возвращает тип API указанного `class`.

<a id="entry-1818557aebbedb"></a>

### `class_get_enum_constants(class: StringName, enum: StringName, no_inheritance: bool = false) → PackedStringArray`

[core_bind.cpp, строка 1784](../source/core/4d5744a7510ae3.html#f208)

Модификаторы `const`

Возвращает массив со всеми ключами в `enum` `class` или его предке.

<a id="entry-faaf0bd0b828c6"></a>

### `class_get_enum_list(class: StringName, no_inheritance: bool = false) → PackedStringArray`

[core_bind.cpp, строка 1770](../source/core/4d5744a7510ae3.html#f207)

Модификаторы `const`

Возвращает массив со всеми перечислениями `class` или его предков.

<a id="entry-83021e582950a1"></a>

### `class_get_integer_constant(class: StringName, name: StringName) → int`

[core_bind.cpp, строка 1759](../source/core/4d5744a7510ae3.html#f205)

Модификаторы `const`

Возвращает значение целочисленной константы `name` `class` или ее предка. Всегда возвращает 0, если константа не может быть найдена.

<a id="entry-10e40e86119a36"></a>

### `class_get_integer_constant_enum(class: StringName, name: StringName, no_inheritance: bool = false) → StringName`

[core_bind.cpp, строка 1798](../source/core/4d5744a7510ae3.html#f209)

Модификаторы `const`

Возвращает значения, перечисляющие целочисленную константу `name` из `class` или ее предка.

<a id="entry-06a1be81c59b12"></a>

### `class_get_integer_constant_list(class: StringName, no_inheritance: bool = false) → PackedStringArray`

[core_bind.cpp, строка 1739](../source/core/4d5744a7510ae3.html#f203)

Модификаторы `const`

Возвращает массив с именами всех целочисленных констант `class` или его предков.

<a id="entry-7bfbaeecd03dfb"></a>

### `class_get_method_argument_count(class: StringName, method: StringName, no_inheritance: bool = false) → int`

[core_bind.cpp, строка 1706](../source/core/4d5744a7510ae3.html#f200)

Модификаторы `const`

Возвращает количество аргументов метода `method` из `class` или его предка, если `no_inheritance` равно `false`.

<a id="entry-ee48bd1dcaa55c"></a>

### `class_get_method_list(class: StringName, no_inheritance: bool = false) → Dictionary[]`

[core_bind.cpp, строка 1710](../source/core/4d5744a7510ae3.html#f201)

Модификаторы `const`

Возвращает массив со всеми методами `class` или его предка, если `no_inheritance` равен `false`. Каждый элемент массива — это [Dictionary](type-Dictionary.md) со следующими ключами: `args`, `default_args`, `flags`, `id`, `name`, `return: (class_name, hint, hint_string, name, type, usage)`.
**Примечание:** В экспортированных сборках релиза отладочная информация недоступна, поэтому возвращаемые словари будут содержать только имена методов.

<a id="entry-676f9c8f422675"></a>

### `class_get_property(object: Object, property: StringName) → Variant`

[core_bind.cpp, строка 1674](../source/core/4d5744a7510ae3.html#f196)

Модификаторы `const`

Возвращает значение `property` от `object` или его предка.

<a id="entry-f1eaab442c231f"></a>

### `class_get_property_default_value(class: StringName, property: StringName) → Variant`

[core_bind.cpp, строка 1693](../source/core/4d5744a7510ae3.html#f198)

Модификаторы `const`

Возвращает значение по умолчанию `property` из `class` или его родительских классов.

<a id="entry-bed08ea65f64db"></a>

### `class_get_property_getter(class: StringName, property: StringName) → StringName`

[core_bind.cpp, строка 1666](../source/core/4d5744a7510ae3.html#f194)

Возвращает имя метода получения `property` из `class`.

<a id="entry-d13d8242345e9d"></a>

### `class_get_property_list(class: StringName, no_inheritance: bool = false) → Dictionary[]`

[core_bind.cpp, строка 1655](../source/core/4d5744a7510ae3.html#f193)

Модификаторы `const`

Возвращает массив со всеми свойствами `class` или его предка, если `no_inheritance` равен `false`.

<a id="entry-308341ba91b9bb"></a>

### `class_get_property_setter(class: StringName, property: StringName) → StringName`

[core_bind.cpp, строка 1670](../source/core/4d5744a7510ae3.html#f195)

Возвращает имя метода установки `property` из `class`.

<a id="entry-5e506bee1ed879"></a>

### `class_get_signal(class: StringName, signal: StringName) → Dictionary`

[core_bind.cpp, строка 1634](../source/core/4d5744a7510ae3.html#f191)

Модификаторы `const`

Возвращает данные `signal` `class` или его предка. Возвращаемое значение — [Dictionary](type-Dictionary.md) со следующими ключами: `args`, `default_args`, `flags`, `id`, `name`, `return: (class_name, hint, hint_string, name, type, usage)`.

<a id="entry-40a7bf6a871753"></a>

### `class_get_signal_list(class: StringName, no_inheritance: bool = false) → Dictionary[]`

[core_bind.cpp, строка 1643](../source/core/4d5744a7510ae3.html#f192)

Модификаторы `const`

Возвращает массив со всеми сигналами `class` или его предка, если `no_inheritance` равен `false`. Каждый элемент массива является [Dictionary](type-Dictionary.md), как описано в `class_get_signal`.

<a id="entry-bb1a68d4c7160f"></a>

### `class_has_enum(class: StringName, name: StringName, no_inheritance: bool = false) → bool`

[core_bind.cpp, строка 1766](../source/core/4d5744a7510ae3.html#f206)

Модификаторы `const`

Возвращает, имеет ли `class` или его предок перечисление с именем `name` или нет.

<a id="entry-7c25aeb53d1315"></a>

### `class_has_integer_constant(class: StringName, name: StringName) → bool`

[core_bind.cpp, строка 1753](../source/core/4d5744a7510ae3.html#f204)

Модификаторы `const`

Возвращает, имеет ли `class` или его предок целочисленную константу с именем `name` или нет.

<a id="entry-d2141a7081e281"></a>

### `class_has_method(class: StringName, method: StringName, no_inheritance: bool = false) → bool`

[core_bind.cpp, строка 1702](../source/core/4d5744a7510ae3.html#f199)

Модификаторы `const`

Возвращает, имеет ли `class` (или его предок, если `no_inheritance` равен `false`) метод с именем `method` или нет.

<a id="entry-400d17bd5d6fa5"></a>

### `class_has_signal(class: StringName, signal: StringName) → bool`

[core_bind.cpp, строка 1630](../source/core/4d5744a7510ae3.html#f190)

Модификаторы `const`

Возвращает, имеет ли `class` или его предок сигнал с именем `signal` или нет.

<a id="entry-bc8e317adc2545"></a>

### `class_set_property(object: Object, property: StringName, value: Variant) → int`

[core_bind.cpp, строка 1681](../source/core/4d5744a7510ae3.html#f197)

Модификаторы `const`

Перечисление результата `Error`

Устанавливает значение `property` для `object` равным `value`.

<a id="entry-18f3e52be3d164"></a>

### `get_class_list() → PackedStringArray`

[core_bind.cpp, строка 1565](../source/core/4d5744a7510ae3.html#f182) · [class_db.cpp, строка 246](../source/core/685d5eb25bcc42.html#f26)

Модификаторы `const`

Возвращает имена всех доступных классов движка.
**Примечание:** Классы, определённые скриптом с `class_name`, не включены в этот список. Вместо этого используйте `ProjectSettings.get_global_class_list`, чтобы получить список классов, определённых скриптом.

<a id="entry-6da96c7549db1d"></a>

### `get_inheriters_from_class(class: StringName) → PackedStringArray`

[core_bind.cpp, строка 1581](../source/core/4d5744a7510ae3.html#f183) · [class_db.cpp, строка 303](../source/core/685d5eb25bcc42.html#f29)

Модификаторы `const`

Возвращает имена всех классов движка, которые напрямую или косвенно наследуют от `class`.

<a id="entry-33f82c582d28c6"></a>

### `get_parent_class(class: StringName) → StringName`

[core_bind.cpp, строка 1595](../source/core/4d5744a7510ae3.html#f184) · [class_db.cpp, строка 361](../source/core/685d5eb25bcc42.html#f35)

Модификаторы `const`

Возвращает родительский класс `class`.

<a id="entry-c4c261f5a3871f"></a>

### `instantiate(class: StringName) → Variant`

[core_bind.cpp, строка 1611](../source/core/4d5744a7510ae3.html#f188) · [class_db.cpp, строка 698](../source/core/685d5eb25bcc42.html#f44)

Модификаторы `const`

Создает экземпляр `class`.

<a id="entry-ecb9da2d6fb7bc"></a>

### `is_class_enabled(class: StringName) → bool`

[core_bind.cpp, строка 1806](../source/core/4d5744a7510ae3.html#f211) · [class_db.cpp, строка 2081](../source/core/685d5eb25bcc42.html#f111)

Модификаторы `const`

Возвращает, включен ли этот `class` или нет.

<a id="entry-a6d80838f64c3a"></a>

### `is_class_enum_bitfield(class: StringName, enum: StringName, no_inheritance: bool = false) → bool`

[core_bind.cpp, строка 1802](../source/core/4d5744a7510ae3.html#f210)

Модификаторы `const`

Возвращает, имеет ли `class` (или его предковые классы, если `no_inheritance` равен `false`) перечисление с именем `enum`, которое является битовым полем.

<a id="entry-1543a4394a1da6"></a>

### `is_parent_class(class: StringName, inherits: StringName) → bool`

[core_bind.cpp, строка 1603](../source/core/4d5744a7510ae3.html#f186) · [class_db.cpp, строка 238](../source/core/685d5eb25bcc42.html#f25)

Модификаторы `const`

Возвращает, является ли `inherits` предком `class` или нет.

## Константы и перечисления

<a id="entry-59ac924554eb81"></a>

### `API_CORE`

Значение `0` · Перечисление `APIType`

Тип класса Native Core.

<a id="entry-533fb60c802388"></a>

### `API_EDITOR`

Значение `1` · Перечисление `APIType`

Тип класса Собственного Редактора.

<a id="entry-78106054561b69"></a>

### `API_EXTENSION`

Значение `2` · Перечисление `APIType`

Тип класса GDExtension.

<a id="entry-d5155ab002a6e8"></a>

### `API_EDITOR_EXTENSION`

Значение `3` · Перечисление `APIType`

Тип класса редактора GDExtension.

<a id="entry-03bd6a144a4e42"></a>

### `API_NONE`

Значение `4` · Перечисление `APIType`

Неизвестный тип класса.

## Реализация в исходниках

- [core/object/class_db.cpp](../source/core/685d5eb25bcc42.html)
- [core/object/class_db.h](../source/core/f94cd5be526d3d.html)
