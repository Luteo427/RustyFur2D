# RDTextureFormat

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDTextureFormat.xml)

Формат текстуры (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-74d31d0b412d93"></a>

### `add_shareable_format(format: int) → void`

Аргумент `format` · Перечисление `RenderingDevice.DataFormat`

Добавляет `format` как допустимый формат для соответствующего свойства `RDTextureView.format_override` [RDTextureView](type-RDTextureView.md). Если какой-либо формат добавляется как общий, то основной `format` также должен быть добавлен.

<a id="entry-51687b1fe38dd5"></a>

### `remove_shareable_format(format: int) → void`

[rendering_device_binds.h, строка 85](../source/servers/6a6a3208b0af7c.html#f6)

Аргумент `format` · Перечисление `RenderingDevice.DataFormat`

Удаляет `format` из списка допустимых форматов, которые могут быть установлены для соответствующего свойства `RDTextureView.format_override`.

## Свойства

<a id="entry-6252d6c2c86f04"></a>

### `array_layers`

Тип `int` · Запись `set_array_layers` · Чтение `get_array_layers` · По умолчанию `1`

Количество слоев в текстуре. Актуально только для массивов 2D-текстур.

<a id="entry-d550a7dbb4c59a"></a>

### `depth`

Тип `int` · Запись `set_depth` · Чтение `get_depth` · По умолчанию `1`

Глубина текстуры (в пикселях). Для 2D-текстур это всегда `1`.

<a id="entry-c74eb13e2c9539"></a>

### `format`

Тип `int` · Запись `set_format` · Чтение `get_format` · Перечисление `RenderingDevice.DataFormat` · По умолчанию `8`

Формат пиксельных данных текстуры.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `int` · Запись `set_height` · Чтение `get_height` · По умолчанию `1`

Высота текстуры (в пикселях).

<a id="entry-a53691aee00f6e"></a>

### `is_discardable`

Тип `bool` · Запись `set_is_discardable` · Чтение `get_is_discardable` · По умолчанию `false`

Если текстура может быть отброшена, ее содержимое не нужно сохранять между кадрами. Этот флаг имеет значение только тогда, когда текстура используется как цель в списке отрисовки.
Эта информация используется [RenderingDevice](type-RenderingDevice.md) для определения того, можно ли отбросить содержимое текстуры, что исключает ненужные записи в память и повышает производительность.

<a id="entry-3430718a45b05a"></a>

### `is_resolve_buffer`

Тип `bool` · Запись `set_is_resolve_buffer` · Чтение `get_is_resolve_buffer` · По умолчанию `false`

Текстура будет использоваться в качестве назначения операции разрешения.

<a id="entry-c68195e3db2efd"></a>

### `mipmaps`

Тип `int` · Запись `set_mipmaps` · Чтение `get_mipmaps` · По умолчанию `1`

Количество MIP-текстур, доступных в текстуре.

<a id="entry-93a61a12a14f59"></a>

### `samples`

Тип `int` · Запись `set_samples` · Чтение `get_samples` · Перечисление `RenderingDevice.TextureSamples` · По умолчанию `0`

Количество образцов, использованных при отборе проб текстуры.

<a id="entry-7588471c6fa99d"></a>

### `texture_type`

Тип `int` · Запись `set_texture_type` · Чтение `get_texture_type` · Перечисление `RenderingDevice.TextureType` · По умолчанию `1`

Тип текстуры.

<a id="entry-9765ead6b50292"></a>

### `usage_bits`

Тип `int` · Запись `set_usage_bits` · Чтение `get_usage_bits` · Перечисление `RenderingDevice.TextureUsageBits` · Битовая маска `true` · По умолчанию `0`

Биты использования текстуры, которые определяют, что можно сделать с использованием текстуры.

<a id="entry-4b9bfb2e646fa5"></a>

### `width`

Тип `int` · Запись `set_width` · Чтение `get_width` · По умолчанию `1`

Ширина текстуры (в пикселях).

## Дополнительные методы в дампе Windows

<a id="entry-c55bad3830bbdf"></a>

### `set_format(p_member: enum::RenderingDevice.DataFormat) → void`

Записывает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b70e6ee9d9653f"></a>

### `get_format() → enum::RenderingDevice.DataFormat`

Возвращает значение свойства `format`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e70c527b6cd41f"></a>

### `set_width(p_member: int) → void`

Записывает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b11d26e3c71035"></a>

### `get_width() → int`

Возвращает значение свойства `width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cd173bcd54c4d0"></a>

### `set_height(p_member: int) → void`

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-993be80fe6c764"></a>

### `get_height() → int`

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ce43f3449e3579"></a>

### `set_depth(p_member: int) → void`

Записывает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-be812ef0ab5d70"></a>

### `get_depth() → int`

Возвращает значение свойства `depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c303c349fd935b"></a>

### `set_array_layers(p_member: int) → void`

Записывает значение свойства `array_layers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98c4ca1c5b6c26"></a>

### `get_array_layers() → int`

Возвращает значение свойства `array_layers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d559884036c972"></a>

### `set_mipmaps(p_member: int) → void`

Записывает значение свойства `mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cd780101ff976c"></a>

### `get_mipmaps() → int`

Возвращает значение свойства `mipmaps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c989c72373ebe5"></a>

### `set_texture_type(p_member: enum::RenderingDevice.TextureType) → void`

Записывает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e6815db3e6f1a"></a>

### `get_texture_type() → enum::RenderingDevice.TextureType`

Возвращает значение свойства `texture_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cea35f24d17dc2"></a>

### `set_samples(p_member: enum::RenderingDevice.TextureSamples) → void`

Записывает значение свойства `samples`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9435102b5d038a"></a>

### `get_samples() → enum::RenderingDevice.TextureSamples`

Возвращает значение свойства `samples`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-507fc30b63c7d8"></a>

### `set_usage_bits(p_member: bitfield::RenderingDevice.TextureUsageBits) → void`

Записывает значение свойства `usage_bits`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c76f7ef98e3051"></a>

### `get_usage_bits() → bitfield::RenderingDevice.TextureUsageBits`

Возвращает значение свойства `usage_bits`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f7b70332241ad2"></a>

### `set_is_resolve_buffer(p_member: bool) → void`

Записывает значение свойства `is_resolve_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-178c50d3a539e1"></a>

### `get_is_resolve_buffer() → bool`

Возвращает значение свойства `is_resolve_buffer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ee8d6223a0502e"></a>

### `set_is_discardable(p_member: bool) → void`

Записывает значение свойства `is_discardable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-085cacee56eb86"></a>

### `get_is_discardable() → bool`

Возвращает значение свойства `is_discardable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
