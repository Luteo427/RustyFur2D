# RDPipelineMultisampleState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineMultisampleState.xml)

Состояние мультисэмплирования конвейера (используется [RenderingDevice](type-RenderingDevice.md)).

[RDPipelineMultisampleState](type-RDPipelineMultisampleState.md) используется для управления тем, как выполняется мультисэмпловое или суперсэмпловое сглаживание при рендеринге с использованием [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-0867dec8f7fe82"></a>

### `enable_alpha_to_coverage`

Тип `bool` · Запись `set_enable_alpha_to_coverage` · Чтение `get_enable_alpha_to_coverage` · По умолчанию `false`

Если `true`, включено альфа-покрытие. Это генерирует временное значение покрытия на основе альфа-компоненты первого цветового вывода фрагмента. Это позволяет альфа-прозрачности использовать многовыборочное сглаживание.

<a id="entry-57673b5575d78b"></a>

### `enable_alpha_to_one`

Тип `bool` · Запись `set_enable_alpha_to_one` · Чтение `get_enable_alpha_to_one` · По умолчанию `false`

Если `true`, альфа принудительно устанавливается на `0.0` или `1.0`. Это позволяет усилить края сглаженных альфа-прозрачностей. Имеет значение только если `enable_alpha_to_coverage` имеет значение `true`.

<a id="entry-a6deaa27e9d292"></a>

### `enable_sample_shading`

Тип `bool` · Запись `set_enable_sample_shading` · Чтение `get_enable_sample_shading` · По умолчанию `false`

Если `true`, включается повыборочное затенение, которое заменяет MSAA на SSAA. Это обеспечивает более качественное сглаживание, которое работает с прозрачными (альфа-ножницы) краями. Это имеет очень высокие затраты производительности. См. также `min_sample_shading`. См. [документацию Vulkan по повыборочному затенению](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#primsrast-sampleshading) для получения более подробной информации.

<a id="entry-d132772828951b"></a>

### `min_sample_shading`

Тип `float` · Запись `set_min_sample_shading` · Чтение `get_min_sample_shading` · По умолчанию `0.0`

Множитель для `sample_count`, определяющий количество сэмплов на фрагмент. Должен находиться в диапазоне `0.0`–`1.0` (включительно). Работает только при значении `true` у `enable_sample_shading`. Если `min_sample_shading` равно `1.0`, вызов фрагмента должен читать только из сэмпла индекса покрытия. Доступ к тайловому изображению запрещён, если `enable_sample_shading` *не* равно `1.0`.

<a id="entry-d3ca775647297a"></a>

### `sample_count`

Тип `int` · Запись `set_sample_count` · Чтение `get_sample_count` · Перечисление `RenderingDevice.TextureSamples` · По умолчанию `0`

Количество выборок MSAA (или выборок SSAA, если `enable_sample_shading` имеет значение `true`) для выполнения. Более высокие значения приводят к лучшему сглаживанию за счет производительности.

<a id="entry-2e5ad92645cb97"></a>

### `sample_masks`

Тип `int[]` · Запись `set_sample_masks` · Чтение `get_sample_masks` · По умолчанию `[]`

Массив масок-примеров. Подробности см. в [документации Vulkan по маскам-примерам](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#fragops-samplemask).

## Дополнительные методы в дампе Windows

<a id="entry-a3c3a09dcc009a"></a>

### `set_sample_count(p_member: enum::RenderingDevice.TextureSamples) → void`

Записывает значение свойства `sample_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d6cd91d0a3afa7"></a>

### `get_sample_count() → enum::RenderingDevice.TextureSamples`

Возвращает значение свойства `sample_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-da111b94dd7db7"></a>

### `set_enable_sample_shading(p_member: bool) → void`

Записывает значение свойства `enable_sample_shading`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9abc29b7c81a4f"></a>

### `get_enable_sample_shading() → bool`

Возвращает значение свойства `enable_sample_shading`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b04fe6acfd3ce0"></a>

### `set_min_sample_shading(p_member: float) → void`

Записывает значение свойства `min_sample_shading`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a399a1c3292050"></a>

### `get_min_sample_shading() → float`

Возвращает значение свойства `min_sample_shading`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7337ff87b50a7e"></a>

### `set_enable_alpha_to_coverage(p_member: bool) → void`

Записывает значение свойства `enable_alpha_to_coverage`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d44571d49a45c"></a>

### `get_enable_alpha_to_coverage() → bool`

Возвращает значение свойства `enable_alpha_to_coverage`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8d6942b5d980bd"></a>

### `set_enable_alpha_to_one(p_member: bool) → void`

Записывает значение свойства `enable_alpha_to_one`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee38377b54df65"></a>

### `get_enable_alpha_to_one() → bool`

Возвращает значение свойства `enable_alpha_to_one`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a700f13d433dd7"></a>

### `set_sample_masks(masks: typedarray::int) → void`

Записывает значение свойства `sample_masks`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5e6cd4b1e8b7df"></a>

### `get_sample_masks() → typedarray::int`

[rendering_device_binds.h, строка 597](../source/servers/6a6a3208b0af7c.html#f48)

Возвращает значение свойства `sample_masks`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
