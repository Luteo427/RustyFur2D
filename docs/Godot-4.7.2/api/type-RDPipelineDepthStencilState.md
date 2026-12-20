# RDPipelineDepthStencilState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineDepthStencilState.xml)

Глубина конвейера/состояние трафарета (используется [RenderingDevice](type-RenderingDevice.md)).

[RDPipelineDepthStencilState](type-RDPipelineDepthStencilState.md) управляет способом выполнения сравнений глубины и трафарета при выборке этих значений с помощью [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-a5d9892456ea3b"></a>

### `back_op_compare`

Тип `int` · Запись `set_back_op_compare` · Чтение `get_back_op_compare` · Перечисление `RenderingDevice.CompareOperator` · По умолчанию `7`

Метод, используемый для сравнения предыдущего значения обратного трафарета и `back_op_reference`.

<a id="entry-b26419f021840e"></a>

### `back_op_compare_mask`

Тип `int` · Запись `set_back_op_compare_mask` · Чтение `get_back_op_compare_mask` · По умолчанию `0`

Выбирает, какие биты из значения заднего трафарета будут сравниваться.

<a id="entry-c349385b81ee3c"></a>

### `back_op_depth_fail`

Тип `int` · Запись `set_back_op_depth_fail` · Чтение `get_back_op_depth_fail` · Перечисление `RenderingDevice.StencilOperation` · По умолчанию `1`

Операция, выполняемая над буфером трафарета для пикселей заднего плана, которые прошли тест трафарета, но не прошли тест глубины.

<a id="entry-4f85a7701b8251"></a>

### `back_op_fail`

Тип `int` · Запись `set_back_op_fail` · Чтение `get_back_op_fail` · Перечисление `RenderingDevice.StencilOperation` · По умолчанию `1`

Операция, выполняемая над буфером трафарета для пикселей заднего плана, не прошедших тест трафарета.

<a id="entry-45924c66f9659f"></a>

### `back_op_pass`

Тип `int` · Запись `set_back_op_pass` · Чтение `get_back_op_pass` · Перечисление `RenderingDevice.StencilOperation` · По умолчанию `1`

Операция, выполняемая над буфером трафарета для пикселей заднего плана, прошедших тест трафарета.

<a id="entry-86a86d6791bc72"></a>

### `back_op_reference`

Тип `int` · Запись `set_back_op_reference` · Чтение `get_back_op_reference` · По умолчанию `0`

Значение, с которым будет сравниваться предыдущее значение обратного трафарета.

<a id="entry-5779eecedac603"></a>

### `back_op_write_mask`

Тип `int` · Запись `set_back_op_write_mask` · Чтение `get_back_op_write_mask` · По умолчанию `0`

Выбирает, какие биты из значения заднего трафарета будут изменены.

<a id="entry-0f85851dda4391"></a>

### `depth_compare_operator`

Тип `int` · Запись `set_depth_compare_operator` · Чтение `get_depth_compare_operator` · Перечисление `RenderingDevice.CompareOperator` · По умолчанию `7`

Метод, используемый для сравнения предыдущих и текущих значений глубины.

<a id="entry-edbdfd177dfdb1"></a>

### `depth_range_max`

Тип `float` · Запись `set_depth_range_max` · Чтение `get_depth_range_max` · По умолчанию `0.0`

Максимальная глубина, которая возвращает `true` для `enable_depth_range`.

<a id="entry-473a9e442dd237"></a>

### `depth_range_min`

Тип `float` · Запись `set_depth_range_min` · Чтение `get_depth_range_min` · По умолчанию `0.0`

Минимальная глубина, которая возвращает `true` для `enable_depth_range`.

<a id="entry-fbb35cb3977493"></a>

### `enable_depth_range`

Тип `bool` · Запись `set_enable_depth_range` · Чтение `get_enable_depth_range` · По умолчанию `false`

Если `true`, каждое значение глубины будет проверено, чтобы увидеть, находится ли оно между `depth_range_min` и `depth_range_max`. Если оно выходит за пределы этих значений, оно отбрасывается.

<a id="entry-468f533efbbdf4"></a>

### `enable_depth_test`

Тип `bool` · Запись `set_enable_depth_test` · Чтение `get_enable_depth_test` · По умолчанию `false`

Если `true`, включается проверка глубины, которая позволяет объектам автоматически перекрываться другими объектами на основе их глубины. Это также позволяет объектам частично перекрываться другими объектами. Если `false`, объекты будут отображаться в том порядке, в котором они были нарисованы (как в 2D-рендере Godot).

<a id="entry-f3679ef8ae0cec"></a>

### `enable_depth_write`

Тип `bool` · Запись `set_enable_depth_write` · Чтение `get_enable_depth_write` · По умолчанию `false`

Если `true`, записывает в буфер глубины всякий раз, когда тест глубины возвращает `true`. Работает только тогда, когда enable_depth_test также `true`.

<a id="entry-7813e7756afb5b"></a>

### `enable_stencil`

Тип `bool` · Запись `set_enable_stencil` · Чтение `get_enable_stencil` · По умолчанию `false`

Если `true`, включается тестирование трафарета. Существуют отдельные буферы трафарета для треугольников, обращенных вперед, и для треугольников, обращенных назад. См. свойства, начинающиеся с "front_op", и свойства с "back_op" для каждого из них.

<a id="entry-b7e749984bbd12"></a>

### `front_op_compare`

Тип `int` · Запись `set_front_op_compare` · Чтение `get_front_op_compare` · Перечисление `RenderingDevice.CompareOperator` · По умолчанию `7`

Метод, используемый для сравнения предыдущего значения трафарета front и `front_op_reference`.

<a id="entry-1802e9053cca02"></a>

### `front_op_compare_mask`

Тип `int` · Запись `set_front_op_compare_mask` · Чтение `get_front_op_compare_mask` · По умолчанию `0`

Выбирает, какие биты из значения переднего трафарета будут сравниваться.

<a id="entry-5428ac8cb78153"></a>

### `front_op_depth_fail`

Тип `int` · Запись `set_front_op_depth_fail` · Чтение `get_front_op_depth_fail` · Перечисление `RenderingDevice.StencilOperation` · По умолчанию `1`

Операция, выполняемая над буфером трафарета для передних пикселей, которые прошли тест трафарета, но не прошли тест глубины.

<a id="entry-5a99e10d2884fd"></a>

### `front_op_fail`

Тип `int` · Запись `set_front_op_fail` · Чтение `get_front_op_fail` · Перечисление `RenderingDevice.StencilOperation` · По умолчанию `1`

Операция, выполняемая над буфером трафарета для передних пикселей, не прошедших тест трафарета.

<a id="entry-4fb67f34980822"></a>

### `front_op_pass`

Тип `int` · Запись `set_front_op_pass` · Чтение `get_front_op_pass` · Перечисление `RenderingDevice.StencilOperation` · По умолчанию `1`

Операция, выполняемая над буфером трафарета для передних пикселей, прошедших тест трафарета.

<a id="entry-14ef5488f909a0"></a>

### `front_op_reference`

Тип `int` · Запись `set_front_op_reference` · Чтение `get_front_op_reference` · По умолчанию `0`

Значение, с которым будет сравниваться предыдущее значение трафарета.

<a id="entry-b52a19c5a21991"></a>

### `front_op_write_mask`

Тип `int` · Запись `set_front_op_write_mask` · Чтение `get_front_op_write_mask` · По умолчанию `0`

Выбирает, какие биты из значения переднего трафарета будут изменены.

## Дополнительные методы в дампе Windows

<a id="entry-2169b2c93f7408"></a>

### `set_enable_depth_test(p_member: bool) → void`

Записывает значение свойства `enable_depth_test`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ad79518e56060a"></a>

### `get_enable_depth_test() → bool`

Возвращает значение свойства `enable_depth_test`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-60e3a8544967ff"></a>

### `set_enable_depth_write(p_member: bool) → void`

Записывает значение свойства `enable_depth_write`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3eecb3d01c374c"></a>

### `get_enable_depth_write() → bool`

Возвращает значение свойства `enable_depth_write`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d919bcef0b0117"></a>

### `set_depth_compare_operator(p_member: enum::RenderingDevice.CompareOperator) → void`

Записывает значение свойства `depth_compare_operator`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a83b484434bf29"></a>

### `get_depth_compare_operator() → enum::RenderingDevice.CompareOperator`

Возвращает значение свойства `depth_compare_operator`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-205e4fcda0177f"></a>

### `set_enable_depth_range(p_member: bool) → void`

Записывает значение свойства `enable_depth_range`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-568625dc8675ce"></a>

### `get_enable_depth_range() → bool`

Возвращает значение свойства `enable_depth_range`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53c88d1b601c74"></a>

### `set_depth_range_min(p_member: float) → void`

Записывает значение свойства `depth_range_min`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48e34530399183"></a>

### `get_depth_range_min() → float`

Возвращает значение свойства `depth_range_min`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-159a05747a7d75"></a>

### `set_depth_range_max(p_member: float) → void`

Записывает значение свойства `depth_range_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-49f3bfe65c8531"></a>

### `get_depth_range_max() → float`

Возвращает значение свойства `depth_range_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d9c380a27bb624"></a>

### `set_enable_stencil(p_member: bool) → void`

Записывает значение свойства `enable_stencil`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6aa618f6494a10"></a>

### `get_enable_stencil() → bool`

Возвращает значение свойства `enable_stencil`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e5f26228d7f451"></a>

### `set_front_op_fail(p_member: enum::RenderingDevice.StencilOperation) → void`

Записывает значение свойства `front_op_fail`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a8915524a1e3c9"></a>

### `get_front_op_fail() → enum::RenderingDevice.StencilOperation`

Возвращает значение свойства `front_op_fail`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8b79aaac191c48"></a>

### `set_front_op_pass(p_member: enum::RenderingDevice.StencilOperation) → void`

Записывает значение свойства `front_op_pass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-542177abe0ab2c"></a>

### `get_front_op_pass() → enum::RenderingDevice.StencilOperation`

Возвращает значение свойства `front_op_pass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-059b7b47cb1211"></a>

### `set_front_op_depth_fail(p_member: enum::RenderingDevice.StencilOperation) → void`

Записывает значение свойства `front_op_depth_fail`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ecf2fa73fd3c69"></a>

### `get_front_op_depth_fail() → enum::RenderingDevice.StencilOperation`

Возвращает значение свойства `front_op_depth_fail`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b0e0ac2d5a5926"></a>

### `set_front_op_compare(p_member: enum::RenderingDevice.CompareOperator) → void`

Записывает значение свойства `front_op_compare`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-81cd8143a0d566"></a>

### `get_front_op_compare() → enum::RenderingDevice.CompareOperator`

Возвращает значение свойства `front_op_compare`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f19e56add4c4c7"></a>

### `set_front_op_compare_mask(p_member: int) → void`

Записывает значение свойства `front_op_compare_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c4b6fd450dbae"></a>

### `get_front_op_compare_mask() → int`

Возвращает значение свойства `front_op_compare_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5cd2b7d7960c0a"></a>

### `set_front_op_write_mask(p_member: int) → void`

Записывает значение свойства `front_op_write_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b91368a4e0d289"></a>

### `get_front_op_write_mask() → int`

Возвращает значение свойства `front_op_write_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5c4727c3058a25"></a>

### `set_front_op_reference(p_member: int) → void`

Записывает значение свойства `front_op_reference`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-555bdbb8ec9ec8"></a>

### `get_front_op_reference() → int`

Возвращает значение свойства `front_op_reference`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-431df3d506ad04"></a>

### `set_back_op_fail(p_member: enum::RenderingDevice.StencilOperation) → void`

Записывает значение свойства `back_op_fail`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e0c98666e9929"></a>

### `get_back_op_fail() → enum::RenderingDevice.StencilOperation`

Возвращает значение свойства `back_op_fail`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-331cf64a6981c9"></a>

### `set_back_op_pass(p_member: enum::RenderingDevice.StencilOperation) → void`

Записывает значение свойства `back_op_pass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-940e2cc6541415"></a>

### `get_back_op_pass() → enum::RenderingDevice.StencilOperation`

Возвращает значение свойства `back_op_pass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-20792f0dfd43cf"></a>

### `set_back_op_depth_fail(p_member: enum::RenderingDevice.StencilOperation) → void`

Записывает значение свойства `back_op_depth_fail`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-82bbd00e30fdba"></a>

### `get_back_op_depth_fail() → enum::RenderingDevice.StencilOperation`

Возвращает значение свойства `back_op_depth_fail`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-70d3e836db7a99"></a>

### `set_back_op_compare(p_member: enum::RenderingDevice.CompareOperator) → void`

Записывает значение свойства `back_op_compare`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee8aa481514bae"></a>

### `get_back_op_compare() → enum::RenderingDevice.CompareOperator`

Возвращает значение свойства `back_op_compare`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e9b2e27fa15b4e"></a>

### `set_back_op_compare_mask(p_member: int) → void`

Записывает значение свойства `back_op_compare_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2a56fe4b574a9f"></a>

### `get_back_op_compare_mask() → int`

Возвращает значение свойства `back_op_compare_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b52d0d54b2eed0"></a>

### `set_back_op_write_mask(p_member: int) → void`

Записывает значение свойства `back_op_write_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-53f15806b5264d"></a>

### `get_back_op_write_mask() → int`

Возвращает значение свойства `back_op_write_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8a3d975e394e32"></a>

### `set_back_op_reference(p_member: int) → void`

Записывает значение свойства `back_op_reference`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6a952b1b96ed79"></a>

### `get_back_op_reference() → int`

Возвращает значение свойства `back_op_reference`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
