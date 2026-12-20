# RDPipelineColorBlendStateAttachment

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineColorBlendStateAttachment.xml)

Присоединение состояния смешивания цветов конвейера (используется [RenderingDevice](type-RenderingDevice.md)).

Управляет тем, как выполняется смешивание между исходными и целевыми фрагментами при использовании [RenderingDevice](type-RenderingDevice.md).
Для справки, вот как реализованы общие пользовательские режимы смешивания в 2D-рендерере Godot:
**Mix:**


```
var attachment = RDPipelineColorBlendStateAttachment.new()
attachment.enable_blend = true
attachment.color_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.src_color_blend_factor = RenderingDevice.BLEND_FACTOR_SRC_ALPHA
attachment.dst_color_blend_factor = RenderingDevice.BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
attachment.alpha_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.src_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
attachment.dst_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
```


**Add:**


```
var attachment = RDPipelineColorBlendStateAttachment.new()
attachment.enable_blend = true
attachment.alpha_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.color_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.src_color_blend_factor = RenderingDevice.BLEND_FACTOR_SRC_ALPHA
attachment.dst_color_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
attachment.src_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_SRC_ALPHA
attachment.dst_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
```


**Subtract:**


```
var attachment = RDPipelineColorBlendStateAttachment.new()
attachment.enable_blend = true
attachment.alpha_blend_op = RenderingDevice.BLEND_OP_REVERSE_SUBTRACT
attachment.color_blend_op = RenderingDevice.BLEND_OP_REVERSE_SUBTRACT
attachment.src_color_blend_factor = RenderingDevice.BLEND_FACTOR_SRC_ALPHA
attachment.dst_color_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
attachment.src_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_SRC_ALPHA
attachment.dst_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
```


**Multiply:**


```
var attachment = RDPipelineColorBlendStateAttachment.new()
attachment.enable_blend = true
attachment.alpha_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.color_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.src_color_blend_factor = RenderingDevice.BLEND_FACTOR_DST_COLOR
attachment.dst_color_blend_factor = RenderingDevice.BLEND_FACTOR_ZERO
attachment.src_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_DST_ALPHA
attachment.dst_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ZERO
```


**Pre-multiplied alpha:**


```
var attachment = RDPipelineColorBlendStateAttachment.new()
attachment.enable_blend = true
attachment.alpha_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.color_blend_op = RenderingDevice.BLEND_OP_ADD
attachment.src_color_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
attachment.dst_color_blend_factor = RenderingDevice.BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
attachment.src_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ONE
attachment.dst_alpha_blend_factor = RenderingDevice.BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-c3182b2de804b1"></a>

### `set_as_mix() → void`

Удобный метод для выполнения стандартного смешивания с прямой (не предварительно умноженной) альфой. Это устанавливает `enable_blend` в `true`, `src_color_blend_factor` в `RenderingDevice.BLEND_FACTOR_SRC_ALPHA`, `dst_color_blend_factor` в `RenderingDevice.BLEND_FACTOR_ONE_MINUS_SRC_ALPHA`, `src_alpha_blend_factor` в `RenderingDevice.BLEND_FACTOR_SRC_ALPHA` и `dst_alpha_blend_factor` в `RenderingDevice.BLEND_FACTOR_ONE_MINUS_SRC_ALPHA`.

## Свойства

<a id="entry-409c2d7c8c67dd"></a>

### `alpha_blend_op`

Тип `int` · Запись `set_alpha_blend_op` · Чтение `get_alpha_blend_op` · Перечисление `RenderingDevice.BlendOperation` · По умолчанию `0`

Режим смешивания, используемый для альфа-канала.

<a id="entry-0f194a6cf8bbfd"></a>

### `color_blend_op`

Тип `int` · Запись `set_color_blend_op` · Чтение `get_color_blend_op` · Перечисление `RenderingDevice.BlendOperation` · По умолчанию `0`

Режим смешивания, используемый для цветовых каналов красного/зеленого/синего.

<a id="entry-0666551d16fc19"></a>

### `dst_alpha_blend_factor`

Тип `int` · Запись `set_dst_alpha_blend_factor` · Чтение `get_dst_alpha_blend_factor` · Перечисление `RenderingDevice.BlendFactor` · По умолчанию `0`

Управляет тем, как определяется коэффициент смешивания для альфа-канала на основе фрагментов назначения.

<a id="entry-6252cf65b24bf7"></a>

### `dst_color_blend_factor`

Тип `int` · Запись `set_dst_color_blend_factor` · Чтение `get_dst_color_blend_factor` · Перечисление `RenderingDevice.BlendFactor` · По умолчанию `0`

Управляет тем, как определяется коэффициент смешивания для цветовых каналов на основе фрагментов назначения.

<a id="entry-f4b6f5eab4c048"></a>

### `enable_blend`

Тип `bool` · Запись `set_enable_blend` · Чтение `get_enable_blend` · По умолчанию `false`

Если `true`, выполняет смешивание между источником и назначением в соответствии с факторами, определенными в `src_color_blend_factor`, `dst_color_blend_factor`, `src_alpha_blend_factor` и `dst_alpha_blend_factor`. Режимы смешивания `color_blend_op` и `alpha_blend_op` также учитываются, при этом `write_r`, `write_g`, `write_b` и `write_a` управляют выводом.

<a id="entry-57c7ee930b8e95"></a>

### `src_alpha_blend_factor`

Тип `int` · Запись `set_src_alpha_blend_factor` · Чтение `get_src_alpha_blend_factor` · Перечисление `RenderingDevice.BlendFactor` · По умолчанию `0`

Управляет тем, как определяется коэффициент смешивания для альфа-канала на основе фрагментов источника.

<a id="entry-67fe428d3f64d9"></a>

### `src_color_blend_factor`

Тип `int` · Запись `set_src_color_blend_factor` · Чтение `get_src_color_blend_factor` · Перечисление `RenderingDevice.BlendFactor` · По умолчанию `0`

Управляет тем, как определяется коэффициент смешивания цветовых каналов на основе фрагментов источника.

<a id="entry-e96e8e977d8f00"></a>

### `write_a`

Тип `bool` · Запись `set_write_a` · Чтение `get_write_a` · По умолчанию `true`

Если `true`, записывает новый альфа-канал в конечный результат.

<a id="entry-011fe9dc598a48"></a>

### `write_b`

Тип `bool` · Запись `set_write_b` · Чтение `get_write_b` · По умолчанию `true`

Если `true`, записывает новый канал синего цвета в конечный результат.

<a id="entry-07ea548f83a767"></a>

### `write_g`

Тип `bool` · Запись `set_write_g` · Чтение `get_write_g` · По умолчанию `true`

Если `true`, записывает новый канал зеленого цвета в конечный результат.

<a id="entry-4e6af1a65c907e"></a>

### `write_r`

Тип `bool` · Запись `set_write_r` · Чтение `get_write_r` · По умолчанию `true`

Если `true`, записывает новый канал красного цвета в конечный результат.

## Дополнительные методы в дампе Windows

<a id="entry-c717931ca89dbb"></a>

### `set_enable_blend(p_member: bool) → void`

Записывает значение свойства `enable_blend`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-15d1e17c6d5d40"></a>

### `get_enable_blend() → bool`

Возвращает значение свойства `enable_blend`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-075a1b1705c8a8"></a>

### `set_src_color_blend_factor(p_member: enum::RenderingDevice.BlendFactor) → void`

Записывает значение свойства `src_color_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-052080700ce1be"></a>

### `get_src_color_blend_factor() → enum::RenderingDevice.BlendFactor`

Возвращает значение свойства `src_color_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2968d3c7d29c2d"></a>

### `set_dst_color_blend_factor(p_member: enum::RenderingDevice.BlendFactor) → void`

Записывает значение свойства `dst_color_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d269fa5d403226"></a>

### `get_dst_color_blend_factor() → enum::RenderingDevice.BlendFactor`

Возвращает значение свойства `dst_color_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aaf6df89d1ccde"></a>

### `set_color_blend_op(p_member: enum::RenderingDevice.BlendOperation) → void`

Записывает значение свойства `color_blend_op`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e23dacb41f660"></a>

### `get_color_blend_op() → enum::RenderingDevice.BlendOperation`

Возвращает значение свойства `color_blend_op`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-71d90e093e7e98"></a>

### `set_src_alpha_blend_factor(p_member: enum::RenderingDevice.BlendFactor) → void`

Записывает значение свойства `src_alpha_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2967d0e1865be"></a>

### `get_src_alpha_blend_factor() → enum::RenderingDevice.BlendFactor`

Возвращает значение свойства `src_alpha_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0541ccd266cbaa"></a>

### `set_dst_alpha_blend_factor(p_member: enum::RenderingDevice.BlendFactor) → void`

Записывает значение свойства `dst_alpha_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a2f7b0b9b7c6a"></a>

### `get_dst_alpha_blend_factor() → enum::RenderingDevice.BlendFactor`

Возвращает значение свойства `dst_alpha_blend_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-17a711f4808f80"></a>

### `set_alpha_blend_op(p_member: enum::RenderingDevice.BlendOperation) → void`

Записывает значение свойства `alpha_blend_op`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b028680be12b0f"></a>

### `get_alpha_blend_op() → enum::RenderingDevice.BlendOperation`

Возвращает значение свойства `alpha_blend_op`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b00910834c3ad2"></a>

### `set_write_r(p_member: bool) → void`

Записывает значение свойства `write_r`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-784beb382171e8"></a>

### `get_write_r() → bool`

Возвращает значение свойства `write_r`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6890dd78c98ec"></a>

### `set_write_g(p_member: bool) → void`

Записывает значение свойства `write_g`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7aa5f91ab29a35"></a>

### `get_write_g() → bool`

Возвращает значение свойства `write_g`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9fb186f2b8cf13"></a>

### `set_write_b(p_member: bool) → void`

Записывает значение свойства `write_b`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42de1340188c06"></a>

### `get_write_b() → bool`

Возвращает значение свойства `write_b`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3121146f7f1ae2"></a>

### `set_write_a(p_member: bool) → void`

Записывает значение свойства `write_a`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-16d3328130a227"></a>

### `get_write_a() → bool`

Возвращает значение свойства `write_a`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
