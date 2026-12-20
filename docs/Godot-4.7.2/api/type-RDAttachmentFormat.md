# RDAttachmentFormat

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDAttachmentFormat.xml)

Формат вложения (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-c74eb13e2c9539"></a>

### `format`

Тип `int` · Запись `set_format` · Чтение `get_format` · Перечисление `RenderingDevice.DataFormat` · По умолчанию `36`

Формат данных вложения.

<a id="entry-93a61a12a14f59"></a>

### `samples`

Тип `int` · Запись `set_samples` · Чтение `get_samples` · Перечисление `RenderingDevice.TextureSamples` · По умолчанию `0`

Количество образцов, использованных при отборе образцов навесного оборудования.

<a id="entry-2e65eadefb7f46"></a>

### `usage_flags`

Тип `int` · Запись `set_usage_flags` · Чтение `get_usage_flags` · По умолчанию `0`

Флаги использования вложения, которые определяют, что с ним можно делать.

## Дополнительные методы в дампе Windows

<a id="entry-c55bad3830bbdf"></a>

### `set_format(p_member: enum::RenderingDevice.DataFormat) → void`

Записывает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b70e6ee9d9653f"></a>

### `get_format() → enum::RenderingDevice.DataFormat`

Возвращает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cea35f24d17dc2"></a>

### `set_samples(p_member: enum::RenderingDevice.TextureSamples) → void`

Записывает значение свойства `samples`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9435102b5d038a"></a>

### `get_samples() → enum::RenderingDevice.TextureSamples`

Возвращает значение свойства `samples`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-44c2ec47e90b17"></a>

### `set_usage_flags(p_member: int) → void`

Записывает значение свойства `usage_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9590e5ec1d2936"></a>

### `get_usage_flags() → int`

Возвращает значение свойства `usage_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
