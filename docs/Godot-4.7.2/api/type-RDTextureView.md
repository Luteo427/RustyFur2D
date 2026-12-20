# RDTextureView

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDTextureView.xml)

Вид текстуры (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7133f2de54f0ce"></a>

### `format_override`

Тип `int` · Запись `set_format_override` · Чтение `get_format_override` · Перечисление `RenderingDevice.DataFormat` · По умолчанию `232`

Необязательное переопределение формата данных для возврата выборочных значений. Соответствующий [RDTextureFormat](type-RDTextureFormat.md) должен иметь это добавленным как общий формат. Значение по умолчанию `RenderingDevice.DATA_FORMAT_MAX` не переопределяет формат.

<a id="entry-d543923488d227"></a>

### `swizzle_a`

Тип `int` · Запись `set_swizzle_a` · Чтение `get_swizzle_a` · Перечисление `RenderingDevice.TextureSwizzle` · По умолчанию `6`

Канал для выборки при выборке альфа-канала.

<a id="entry-4a63f5038df231"></a>

### `swizzle_b`

Тип `int` · Запись `set_swizzle_b` · Чтение `get_swizzle_b` · Перечисление `RenderingDevice.TextureSwizzle` · По умолчанию `5`

Канал для выборки при выборке канала синего цвета.

<a id="entry-aa7a55402cac8c"></a>

### `swizzle_g`

Тип `int` · Запись `set_swizzle_g` · Чтение `get_swizzle_g` · Перечисление `RenderingDevice.TextureSwizzle` · По умолчанию `4`

Канал для выборки при выборке канала зеленого цвета.

<a id="entry-0abfb73d898548"></a>

### `swizzle_r`

Тип `int` · Запись `set_swizzle_r` · Чтение `get_swizzle_r` · Перечисление `RenderingDevice.TextureSwizzle` · По умолчанию `3`

Канал для выборки при выборке канала красного цвета.

## Дополнительные методы в дампе Windows

<a id="entry-70705dcb1158c7"></a>

### `set_format_override(p_member: enum::RenderingDevice.DataFormat) → void`

Записывает значение свойства `format_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ad5cfa914f8de"></a>

### `get_format_override() → enum::RenderingDevice.DataFormat`

Возвращает значение свойства `format_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f4183f086135ab"></a>

### `set_swizzle_r(p_member: enum::RenderingDevice.TextureSwizzle) → void`

Записывает значение свойства `swizzle_r`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e4857525ce03ea"></a>

### `get_swizzle_r() → enum::RenderingDevice.TextureSwizzle`

Возвращает значение свойства `swizzle_r`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e443a69e1661c2"></a>

### `set_swizzle_g(p_member: enum::RenderingDevice.TextureSwizzle) → void`

Записывает значение свойства `swizzle_g`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff0d48356afda8"></a>

### `get_swizzle_g() → enum::RenderingDevice.TextureSwizzle`

Возвращает значение свойства `swizzle_g`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b62374c77f3f54"></a>

### `set_swizzle_b(p_member: enum::RenderingDevice.TextureSwizzle) → void`

Записывает значение свойства `swizzle_b`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5cc80fc09cbcf5"></a>

### `get_swizzle_b() → enum::RenderingDevice.TextureSwizzle`

Возвращает значение свойства `swizzle_b`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-13756df7f9884f"></a>

### `set_swizzle_a(p_member: enum::RenderingDevice.TextureSwizzle) → void`

Записывает значение свойства `swizzle_a`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3fefccf4b78844"></a>

### `get_swizzle_a() → enum::RenderingDevice.TextureSwizzle`

Возвращает значение свойства `swizzle_a`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
