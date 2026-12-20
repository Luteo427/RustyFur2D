# RenderingDevice

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RenderingDevice.xml)

Абстракция для работы с современными низкоуровневыми графическими API.

[RenderingDevice](type-RenderingDevice.md) — это абстракция для работы с современными низкоуровневыми графическими API, такими как Vulkan. По сравнению с [RenderingServer](type-RenderingServer.md) (который работает с собственными подсистемами рендеринга Godot), [RenderingDevice](type-RenderingDevice.md) гораздо более низкого уровня и позволяет работать более напрямую с базовыми графическими API. [RenderingDevice](type-RenderingDevice.md) используется в Godot для поддержки нескольких современных низкоуровневых графических API, одновременно уменьшая объем требуемого дублирования кода. [RenderingDevice](type-RenderingDevice.md) также можно использовать в ваших собственных проектах для выполнения вещей, которые не отображаются [RenderingServer](type-RenderingServer.md) или высокоуровневыми узлами, например, с использованием вычислительных шейдеров.
При запуске Godot создает глобальный [RenderingDevice](type-RenderingDevice.md), который можно получить с помощью `RenderingServer.get_rendering_device`. Этот глобальный [RenderingDevice](type-RenderingDevice.md) выполняет отрисовку на экране.
**Локальные устройства рендеринга:** Используя `RenderingServer.create_local_rendering_device`, вы можете создать «вторичные» устройства рендеринга для выполнения операций рисования и вычислений GPU в отдельных потоках.
**Примечание:** [RenderingDevice](type-RenderingDevice.md) предполагает промежуточные знания современных графических API, таких как Vulkan, Direct3D 12, Metal или WebGPU. Эти графические API являются более низкоуровневыми, чем OpenGL или Direct3D 11, требуя от вас выполнения того, что ранее выполнялось самим графическим драйвером. Если у вас возникли трудности с пониманием концепций, используемых в этом классе, следуйте [Учебнику Vulkan](https://vulkan-tutorial.com/) или [Руководству Vulkan](https://vkguide.dev/). Рекомендуется иметь существующие знания современных OpenGL или Direct3D 11, прежде чем пытаться изучить низкоуровневый графический API.
**Примечание:** [RenderingDevice](type-RenderingDevice.md) недоступно при работе в режиме headless или при использовании метода рендеринга Compatibility.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Using compute shaders](../manual/tutorials/shaders/compute_shaders.html)

## Методы

<a id="entry-19b60ceabbc43a"></a>

### `barrier(from: int = 32767, to: int = 32767) → void`

[rendering_device.cpp, строка 7101](../source/servers/9e25413e59aed0.html#f184)

Аргумент `from` · Перечисление `RenderingDevice.BarrierMask` · Битовая маска `true`

Аргумент `to` · Перечисление `RenderingDevice.BarrierMask` · Битовая маска `true`

Этот метод ничего не даёт.

**deprecated** Барьеры автоматически вставляются RenderingDevice.

<a id="entry-da010c45dfc3bd"></a>

### `blas_build(blas: RID) → int`

[rendering_device.cpp, строка 446](../source/servers/9e25413e59aed0.html#f20)

Перечисление результата `Error`

Создаёт `blas`.

**experimental** 

<a id="entry-e3224a0eb4f4e3"></a>

### `blas_create(geometries: RDAccelerationStructureGeometry[], flags: int) → RID`

[rendering_device.cpp, строка 304](../source/servers/9e25413e59aed0.html#f17)

Аргумент `flags` · Перечисление `RenderingDevice.AccelerationStructureFlagBits` · Битовая маска `true`

Создает новую структуру ускорения нижнего уровня (BLAS). Доступ к ней осуществляется с помощью возвращаемого RID.
После завершения работы с RID вам потребуется освободить его, используя метод `free_rid` объекта RenderingDevice.

**experimental** 

<a id="entry-7f577cceab03a6"></a>

### `buffer_clear(buffer: RID, offset: int, size_bytes: int) → int`

[rendering_device.cpp, строка 1256](../source/servers/9e25413e59aed0.html#f41)

Перечисление результата `Error`

Очищает содержимое `buffer`, очищая `size_bytes` байт, начиная с `offset`.
Выводит ошибку, если:
- размер не кратен четырем
- область, указанная `offset` + `size_bytes`, превышает буфер
- в данный момент активен список отрисовки (создан `draw_list_begin`)
- в данный момент активен список вычислений (создан `compute_list_begin`)

<a id="entry-62af1c90ed35d9"></a>

### `buffer_copy(src_buffer: RID, dst_buffer: RID, src_offset: int, dst_offset: int, size: int) → int`

[rendering_device.cpp, строка 1044](../source/servers/9e25413e59aed0.html#f35)

Перечисление результата `Error`

Копирует `size` байт из `src_buffer` в `src_offset` в `dst_buffer` в `dst_offset`.
Выводит ошибку, если:
- `size` превышает размер `src_buffer` или `dst_buffer` в соответствующих смещениях
- в данный момент активен список отрисовки (создан методом `draw_list_begin`)
- в данный момент активен список вычислений (создан методом `compute_list_begin`)

<a id="entry-f2880bfad72e48"></a>

### `buffer_get_data(buffer: RID, offset_bytes: int = 0, size_bytes: int = 0) → PackedByteArray`

[rendering_device.cpp, строка 1288](../source/servers/9e25413e59aed0.html#f42)

Возвращает копию данных указанного `buffer`, опционально `offset_bytes` и `size_bytes` могут быть установлены для копирования только части буфера.
**Примечание:** Этот метод заблокирует работу GPU, пока данные не будут извлечены. Обратитесь к `buffer_get_data_async` для альтернативы, которая возвращает данные более производительным способом.

<a id="entry-edcd13ab5d6a1f"></a>

### `buffer_get_data_async(buffer: RID, callback: Callable, offset_bytes: int = 0, size_bytes: int = 0) → int`

[rendering_device.cpp, строка 1335](../source/servers/9e25413e59aed0.html#f43)

Перечисление результата `Error`

Асинхронная версия `buffer_get_data`. RenderingDevice вызовет `callback` в определенном количестве кадров с данными, которые были в буфере на момент запроса.
**Примечание:** На данный момент задержка соответствует количеству кадров, указанному `ProjectSettings.rendering/rendering_device/vsync/frame_queue_size`.
**Примечание:** Загрузка больших буферов может иметь непомерно высокую стоимость для реального времени даже при использовании асинхронного метода из-за ограничений пропускной способности оборудования. При работе с большими ресурсами вы можете настроить такие параметры, как `ProjectSettings.rendering/rendering_device/staging_buffer/block_size_kb`, чтобы улучшить скорость передачи за счет дополнительной памяти.


```
func _buffer_get_data_callback(array):
	value = array.decode_u32(0)

...

rd.buffer_get_data_async(buffer, _buffer_get_data_callback)
```

<a id="entry-305d0281e1927f"></a>

### `buffer_get_device_address(buffer: RID) → int`

[rendering_device.cpp, строка 1421](../source/servers/9e25413e59aed0.html#f44)

Возвращает адрес указанного `buffer`, который может быть передан шейдерам любым способом для доступа к базовым данным. Буфер должен быть создан с включенной этой функцией.
**Примечание:** Вы должны проверить, поддерживает ли графический процессор эту функцию, вызвав `has_feature` с `SUPPORTS_BUFFER_DEVICE_ADDRESS` в качестве параметра.

<a id="entry-0636dfc09cda91"></a>

### `buffer_update(buffer: RID, offset: int, size_bytes: int, data: PackedByteArray) → int`

[rendering_device.cpp, строка 1166](../source/servers/9e25413e59aed0.html#f37)

Перечисление результата `Error`

Обновляет область размером `size_bytes` байт, начиная с `offset`, в буфере с указанными `data`.
Выводит ошибку, если:
- область, указанная `offset` + `size_bytes`, превышает буфер
- в данный момент активен список отрисовки (создан `draw_list_begin`)
- в данный момент активен список вычислений (создан `compute_list_begin`)

<a id="entry-03826f0ab246f1"></a>

### `capture_timestamp(name: String) → void`

[rendering_device.cpp, строка 8699](../source/servers/9e25413e59aed0.html#f244)

Создает маркер временной метки с указанным `name`. Используется для отчетов о производительности с методами `get_captured_timestamp_cpu_time`, `get_captured_timestamp_gpu_time` и `get_captured_timestamp_name`.

<a id="entry-2ba331f78781fe"></a>

### `compute_list_add_barrier(compute_list: int) → void`

[rendering_device.cpp, строка 7068](../source/servers/9e25413e59aed0.html#f182)

Повышает вычислительный барьер Vulkan в указанном `compute_list`.

<a id="entry-a36b5e1a1af29e"></a>

### `compute_list_begin() → int`

[rendering_device.cpp, строка 6654](../source/servers/9e25413e59aed0.html#f175)

Начинает список команд вычислений, созданных с помощью методов `compute_*`. Возвращаемое значение должно быть передано другим функциям `compute_list_*`.
Нельзя одновременно создавать несколько списков вычислений; сначала необходимо завершить предыдущий список вычислений с помощью `compute_list_end`.
Простая операция вычислений может выглядеть следующим образом (код не является полным примером):


```
var rd = RenderingDevice.new()
var compute_list = rd.compute_list_begin()

rd.compute_list_bind_compute_pipeline(compute_list, compute_shader_dilate_pipeline)
rd.compute_list_bind_uniform_set(compute_list, compute_base_uniform_set, 0)
rd.compute_list_bind_uniform_set(compute_list, dilate_uniform_set, 1)

for i in atlas_slices:
	rd.compute_list_set_push_constant(compute_list, push_constant, push_constant.size())
	rd.compute_list_dispatch(compute_list, group_size.x, group_size.y, group_size.z)
	# No barrier, let them run all together.

rd.compute_list_end()
```

<a id="entry-bb878818b54f36"></a>

### `compute_list_bind_compute_pipeline(compute_list: int, compute_pipeline: RID) → void`

[rendering_device.cpp, строка 6667](../source/servers/9e25413e59aed0.html#f176)

Сообщает GPU, какой вычислительный конвейер использовать при обработке списка вычислений. Если шейдер изменился с момента последнего вызова этой функции, Godot отвяжет все наборы дескрипторов и заново привяжет их внутри `compute_list_dispatch`.

<a id="entry-b197c02b24e3ed"></a>

### `compute_list_bind_uniform_set(compute_list: int, uniform_set: RID, set_index: int) → void`

[rendering_device.cpp, строка 6744](../source/servers/9e25413e59aed0.html#f177)

Связывает `uniform_set` с этим `compute_list`. Godot гарантирует, что все текстуры в uniform set имеют правильные маски доступа Vulkan. Если Godot пришлось бы изменить маски доступа текстур, он поднимет барьер памяти изображений Vulkan.

<a id="entry-e86d0cfa6108d8"></a>

### `compute_list_dispatch(compute_list: int, x_groups: int, y_groups: int, z_groups: int) → void`

[rendering_device.cpp, строка 6806](../source/servers/9e25413e59aed0.html#f179)

Отправляет список вычислений для обработки на GPU. Это эквивалент вычислений `draw_list_draw`.

<a id="entry-d1b3dc87473802"></a>

### `compute_list_dispatch_indirect(compute_list: int, buffer: RID, offset: int) → void`

[rendering_device.cpp, строка 6951](../source/servers/9e25413e59aed0.html#f181)

Отправляет список вычислений для обработки на GPU с заданными числами групп, сохраненными в `buffer` по адресу `offset`. Буфер должен быть создан с флагом `STORAGE_BUFFER_USAGE_DISPATCH_INDIRECT`.

<a id="entry-f3abb3e0100067"></a>

### `compute_list_end() → void`

[rendering_device.cpp, строка 7090](../source/servers/9e25413e59aed0.html#f183)

Завершает список команд вычисления, созданных с помощью методов `compute_*`.

<a id="entry-84614b2fb0e187"></a>

### `compute_list_set_push_constant(compute_list: int, buffer: PackedByteArray, size_bytes: int) → void`

[rendering_device.cpp, строка 6783](../source/servers/9e25413e59aed0.html#f178)

Устанавливает данные константы push в `buffer` для указанного `compute_list`. Шейдер определяет, как используются эти двоичные данные. Размер буфера в байтах также должен быть указан в `size_bytes` (его можно получить, вызвав метод `PackedByteArray.size` для переданного `buffer`).

<a id="entry-414404eeb2b32c"></a>

### `compute_pipeline_create(shader: RID, specialization_constants: RDPipelineSpecializationConstant[] = []) → RID`

[rendering_device.cpp, строка 5021](../source/servers/9e25413e59aed0.html#f127)

Создает новый вычислительный конвейер. Доступ к нему осуществляется по возвращаемому RID.
После завершения работы с RID вам потребуется освободить его, используя `free_rid` объекта RenderingDevice.
Он будет освобожден автоматически при освобождении `shader`.

<a id="entry-09f63687c604d1"></a>

### `compute_pipeline_is_valid(compute_pipeline: RID) → bool`

[rendering_device.cpp, строка 5078](../source/servers/9e25413e59aed0.html#f128)

Возвращает `true`, если вычислительный конвейер, указанный RID `compute_pipeline`, действителен, в противном случае — `false`.

<a id="entry-b0622f0fd5aedd"></a>

### `create_local_device() → RenderingDevice`

[rendering_device.cpp, строка 9026](../source/servers/9e25413e59aed0.html#f265)

Создайте новый локальный [RenderingDevice](type-RenderingDevice.md). Это наиболее полезно для выполнения вычислительных операций на GPU независимо от остального движка.

<a id="entry-41c8c7dd71a3e8"></a>

### `draw_command_begin_label(name: String, color: Color) → void`

[rendering_device.cpp, строка 7814](../source/servers/9e25413e59aed0.html#f215)

Создайте область метки отладки буфера команд, которая может отображаться в сторонних инструментах, таких как [RenderDoc](https://renderdoc.org/). Все области должны заканчиваться вызовом `draw_command_end_label`. При просмотре линейной серии отправок в одну очередь вызовы `draw_command_begin_label` и `draw_command_end_label` должны быть согласованы и сбалансированы.
Расширение Vulkan `VK_EXT_DEBUG_UTILS_EXTENSION_NAME` должно быть доступно и включено для работы области метки отладки буфера команд. См. также `draw_command_end_label`.

<a id="entry-b85ff33357acd2"></a>

### `draw_command_end_label() → void`

[rendering_device.cpp, строка 7830](../source/servers/9e25413e59aed0.html#f217)

Завершает область метки отладки буфера команд, начатую вызовом `draw_command_begin_label`.

<a id="entry-0fd78c0bbc4bb6"></a>

### `draw_command_insert_label(name: String, color: Color) → void`

[rendering_device.cpp, строка 7825](../source/servers/9e25413e59aed0.html#f216)

Этот метод ничего не даёт.

**deprecated** Вставка меток больше не применяется из-за переупорядочивания команд.

<a id="entry-0da1f7fd6e65b4"></a>

### `draw_list_begin(framebuffer: RID, draw_flags: int = 0, clear_color_values: PackedColorArray = PackedColorArray(), clear_depth_value: float = 1.0, clear_stencil_value: int = 0, region: Rect2 = Rect2(0, 0, 0, 0), breadcrumb: int = 0) → int`

[rendering_device.cpp, строка 5550](../source/servers/9e25413e59aed0.html#f148)

Аргумент `draw_flags` · Перечисление `RenderingDevice.DrawFlags` · Битовая маска `true`

Начинает список команд растрового рисования, созданных с помощью методов `draw_*`. Возвращаемое значение должно быть передано другим функциям `draw_list_*`.
Нельзя одновременно создавать несколько списков рисования; сначала необходимо завершить предыдущий список рисования с помощью `draw_list_end`.
Простая операция рисования может выглядеть так (код не является полным примером):


```
var rd = RenderingDevice.new()
var clear_colors = PackedColorArray([Color(0, 0, 0, 0), Color(0, 0, 0, 0), Color(0, 0, 0, 0)])
var draw_list = rd.draw_list_begin(framebuffers[i], RenderingDevice.CLEAR_COLOR_ALL, clear_colors, true, 1.0f, true, 0, Rect2(), RenderingDevice.OPAQUE_PASS)

# Рисовать непрозрачно.
rd.draw_list_bind_render_pipeline(draw_list, raster_pipeline)
rd.draw_list_bind_uniform_set(draw_list, raster_base_uniform, 0)
rd.draw_list_set_push_constant(draw_list, raster_push_constant, raster_push_constant.size())
rd.draw_list_draw(draw_list, false, 1, slice_triangle_count[i] * 3)
# Нарисовать проволоку.
rd.draw_list_bind_render_pipeline(draw_list, raster_pipeline_wire)
rd.draw_list_bind_uniform_set(draw_list, raster_base_uniform, 0)
rd.draw_list_set_push_constant(draw_list, raster_push_constant, raster_push_constant.size())
rd.draw_list_draw(draw_list, false, 1, slice_triangle_count[i] * 3)

rd.draw_list_end()
```


`draw_flags` указывает, следует ли очищать или игнорировать прикрепленные текстуры буфера кадра. Для каждого отдельного прикрепления можно использовать только один из двух флагов. Игнорирование прикрепления означает, что любое содержимое, существовавшее до списка отрисовки, будет полностью отброшено, что снижает пропускную способность памяти, используемую проходом рендеринга, но приводит к мусорным результатам, если пиксели не заменяются. Поведение по умолчанию позволяет движку определять правильную операцию для использования, если текстура отбрасывается, что может привести к повышению производительности. См. [RDTextureFormat](type-RDTextureFormat.md) или `texture_set_discardable`.
Параметр `breadcrumb` может быть произвольным 32-битным целым числом, полезным для диагностики сбоев GPU. Если Godot собран в режиме разработки или отладки; при сбое GPU Godot выведет дамп всех шейдеров, которые выполнялись во время сбоя, а breadcrumb полезен для диагностики того, к каким проходам относятся эти шейдеры.
Он не влияет на поведение рендеринга и может быть установлен на 0. Рекомендуется использовать перечисления `BreadcrumbMarker` для согласованности, но это не обязательно. Также возможно использовать побитовые операции для добавления дополнительных данных. Пример:


```
rd.draw_list_begin(fb[i], RenderingDevice.CLEAR_COLOR_ALL, clear_colors, true, 1.0f, true, 0, Rect2(), RenderingDevice.OPAQUE_PASS | 5)
```

<a id="entry-27af567349b7f9"></a>

### `draw_list_begin_for_screen(screen: int = 0, clear_color: Color = Color(0, 0, 0, 1)) → int`

[rendering_device.cpp, строка 5512](../source/servers/9e25413e59aed0.html#f146)

Высокоуровневый вариант `draw_list_begin`, с параметрами, автоматически настраиваемыми для рисования в окне, указанном идентификатором `screen`.
**Примечание:** Не может использоваться с локальными RenderingDevices, так как у них нет экрана. При вызове на локальном RenderingDevice `draw_list_begin_for_screen` возвращает `INVALID_ID`.

<a id="entry-b3d6522c74a8f8"></a>

### `draw_list_begin_split(framebuffer: RID, splits: int, initial_color_action: int, final_color_action: int, initial_depth_action: int, final_depth_action: int, clear_color_values: PackedColorArray = PackedColorArray(), clear_depth: float = 1.0, clear_stencil: int = 0, region: Rect2 = Rect2(0, 0, 0, 0), storage_textures: RID[] = []) → PackedInt64Array`

[rendering_device.cpp, строка 5676](../source/servers/9e25413e59aed0.html#f149)

Аргумент `initial_color_action` · Перечисление `RenderingDevice.InitialAction`

Аргумент `final_color_action` · Перечисление `RenderingDevice.FinalAction`

Аргумент `initial_depth_action` · Перечисление `RenderingDevice.InitialAction`

Аргумент `final_depth_action` · Перечисление `RenderingDevice.FinalAction`

Этот метод ничего не делает и всегда возвращает пустой [PackedInt64Array](type-PackedInt64Array.md).

**deprecated** Разделенные списки отрисовки автоматически используются RenderingDevice.

<a id="entry-c58bde6f1bfb27"></a>

### `draw_list_bind_index_array(draw_list: int, index_array: RID) → void`

[rendering_device.cpp, строка 5943](../source/servers/9e25413e59aed0.html#f155)

Связывает `index_array` с указанным `draw_list`.

<a id="entry-fb391a3e4991f0"></a>

### `draw_list_bind_render_pipeline(draw_list: int, render_pipeline: RID) → void`

[rendering_device.cpp, строка 5689](../source/servers/9e25413e59aed0.html#f151)

Связывает `render_pipeline` с указанным `draw_list`.

<a id="entry-26d30f04554994"></a>

### `draw_list_bind_uniform_set(draw_list: int, uniform_set: RID, set_index: int) → void`

[rendering_device.cpp, строка 5776](../source/servers/9e25413e59aed0.html#f152)

Связывает `uniform_set` с указанным `draw_list`. Также необходимо указать `set_index`, который представляет собой идентификатор, начинающийся с `0`, который должен соответствовать ожидаемому списку отрисовки.

<a id="entry-f7eacdc4271b43"></a>

### `draw_list_bind_vertex_array(draw_list: int, vertex_array: RID) → void`

[rendering_device.cpp, строка 5814](../source/servers/9e25413e59aed0.html#f153)

Связывает `vertex_array` с указанным `draw_list`.

<a id="entry-60545768df27fd"></a>

### `draw_list_bind_vertex_buffers_format(draw_list: int, vertex_format: int, vertex_count: int, vertex_buffers: RID[], offsets: PackedInt64Array = PackedInt64Array()) → void`

[rendering_device.cpp, строка 5843](../source/servers/9e25413e59aed0.html#f154)

Привязывает набор из `vertex_buffers` непосредственно к указанному `draw_list` с использованием `vertex_format` без создания RID массива вершин. Укажите количество вершин в `vertex_count`; также могут быть указаны необязательные байты для каждого буфера `offsets`.

<a id="entry-b18cef0d4f6dd0"></a>

### `draw_list_disable_scissor(draw_list: int) → void`

[rendering_device.cpp, строка 6296](../source/servers/9e25413e59aed0.html#f162)

Удаляет и отключает прямоугольник ножниц для указанного `draw_list`. См. также `draw_list_enable_scissor`.

<a id="entry-ca099269f73956"></a>

### `draw_list_draw(draw_list: int, use_indices: bool, instances: int, procedural_vertex_count: int = 0) → void`

[rendering_device.cpp, строка 5996](../source/servers/9e25413e59aed0.html#f158)

Отправляет `draw_list` для рендеринга на GPU. Это растровый эквивалент `compute_list_dispatch`.

<a id="entry-66eb4e929fedbc"></a>

### `draw_list_draw_indirect(draw_list: int, use_indices: bool, buffer: RID, offset: int = 0, draw_count: int = 1, stride: int = 0) → void`

[rendering_device.cpp, строка 6159](../source/servers/9e25413e59aed0.html#f159)

Отправляет `draw_list` для рендеринга на GPU с заданными параметрами, сохраненными в `buffer` по адресу `offset`. Параметры являются целыми числами: количество вершин, количество экземпляров, первая вершина, первый экземпляр. А при использовании индексов: количество индексов, количество экземпляров, первый индекс, смещение вершин, первый экземпляр. Буфер должен быть создан с флагом `STORAGE_BUFFER_USAGE_DISPATCH_INDIRECT`.

<a id="entry-d4feaec62ef827"></a>

### `draw_list_enable_scissor(draw_list: int, rect: Rect2 = Rect2(0, 0, 0, 0)) → void`

[rendering_device.cpp, строка 6279](../source/servers/9e25413e59aed0.html#f161)

Создает прямоугольник-ножницы и включает его для указанного `draw_list`. Прямоугольники-ножницы используются для обрезки путем отбрасывания фрагментов, которые выходят за пределы указанной прямоугольной части экрана. См. также `draw_list_disable_scissor`.
**Примечание:** Указанный `rect` автоматически пересекается с размерами экрана, что означает, что он не может превышать размеры экрана.

<a id="entry-561707cb6ef8d9"></a>

### `draw_list_end() → void`

[rendering_device.cpp, строка 6347](../source/servers/9e25413e59aed0.html#f168)

Завершает список команд растрового рисования, созданных с помощью методов `draw_*`.

<a id="entry-6bd310a62d2e65"></a>

### `draw_list_set_blend_constants(draw_list: int, color: Color) → void`

[rendering_device.cpp, строка 5681](../source/servers/9e25413e59aed0.html#f150)

Устанавливает константы смешивания для указанного `draw_list` в `color`. Константы смешивания используются только в том случае, если графический конвейер создан с установленным флагом `DYNAMIC_STATE_BLEND_CONSTANTS`.

<a id="entry-137f8b4cd7e8f2"></a>

### `draw_list_set_push_constant(draw_list: int, buffer: PackedByteArray, size_bytes: int) → void`

[rendering_device.cpp, строка 5979](../source/servers/9e25413e59aed0.html#f157)

Устанавливает данные константы push в `buffer` для указанного `draw_list`. Шейдер определяет, как используются эти двоичные данные. Размер буфера в байтах также должен быть указан в `size_bytes` (его можно получить, вызвав метод `PackedByteArray.size` для переданного `buffer`).

<a id="entry-9141b6abb1b088"></a>

### `draw_list_switch_to_next_pass() → int`

[rendering_device.cpp, строка 6310](../source/servers/9e25413e59aed0.html#f164)

Переключается на следующий проход розыгрыша.

<a id="entry-9008b36980f509"></a>

### `draw_list_switch_to_next_pass_split(splits: int) → PackedInt64Array`

[rendering_device.cpp, строка 6329](../source/servers/9e25413e59aed0.html#f165)

Этот метод ничего не делает и всегда возвращает пустой [PackedInt64Array](type-PackedInt64Array.md).

**deprecated** Разделенные списки отрисовки автоматически используются RenderingDevice.

<a id="entry-31c33221a2937c"></a>

### `framebuffer_create(textures: RID[], validate_with_format: int = -1, view_count: int = 1) → RID`

[rendering_device.cpp, строка 3630](../source/servers/9e25413e59aed0.html#f98)

Создаёт новый буфер кадров. Доступ к нему осуществляется по возвращаемому RID.
После завершения работы с RID вам потребуется освободить его с помощью `free_rid` объекта RenderingDevice.
Он будет освобождён автоматически при освобождении любого из `textures`.

<a id="entry-fd9357631fe2f9"></a>

### `framebuffer_create_empty(size: Vector2i, samples: int = 0, validate_with_format: int = -1) → RID`

[rendering_device.cpp, строка 3605](../source/servers/9e25413e59aed0.html#f97)

Аргумент `samples` · Перечисление `RenderingDevice.TextureSamples`

Создает новый пустой буфер кадра. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-e3729a42f42054"></a>

### `framebuffer_create_multipass(textures: RID[], passes: RDFramebufferPass[], validate_with_format: int = -1, view_count: int = 1) → RID`

[rendering_device.cpp, строка 3665](../source/servers/9e25413e59aed0.html#f99)

Создаёт новый многопроходный буфер кадров. Доступ к нему осуществляется по возвращаемому RID.
После завершения работы с RID вам потребуется освободить его с помощью `free_rid` объекта RenderingDevice.
Он будет освобождён автоматически при освобождении любого из `textures`.

<a id="entry-7bb7ec5657eddf"></a>

### `framebuffer_format_create(attachments: RDAttachmentFormat[], view_count: int = 1) → int`

[rendering_device.cpp, строка 3493](../source/servers/9e25413e59aed0.html#f93)

Создает новый формат буфера кадра с указанными `attachments` и `view_count`. Возвращает уникальный идентификатор формата буфера кадра нового буфера кадра.
Если `view_count` больше или равно `2`, включает multiview, который используется для рендеринга VR. Для этого требуется поддержка расширения Vulkan multiview.

<a id="entry-f34dd821e31025"></a>

### `framebuffer_format_create_empty(samples: int = 0) → int`

[rendering_device.cpp, строка 3560](../source/servers/9e25413e59aed0.html#f95)

Аргумент `samples` · Перечисление `RenderingDevice.TextureSamples`

Создает новый пустой формат буфера кадра с указанным числом `samples` и возвращает его идентификатор.

<a id="entry-8c22c989b45ed0"></a>

### `framebuffer_format_create_multipass(attachments: RDAttachmentFormat[], passes: RDFramebufferPass[], view_count: int = 1) → int`

[rendering_device.cpp, строка 3510](../source/servers/9e25413e59aed0.html#f94)

Создает многопроходный формат буфера кадров с указанными `attacheds`, `pass` и `view_count` и возвращает его идентификатор. Если `view_count` больше или равно `2`, включает multiview, который используется для рендеринга VR. Для этого требуется поддержка расширения Vulkan multiview.

<a id="entry-3f23eda1e7af47"></a>

### `framebuffer_format_get_texture_samples(format: int, render_pass: int = 0) → int`

[rendering_device.cpp, строка 3595](../source/servers/9e25413e59aed0.html#f96)

Перечисление результата `RenderingDevice.TextureSamples`

Возвращает количество образцов текстуры, используемых для заданного идентификатора буфера кадра `format` (возвращается `framebuffer_get_format`).

<a id="entry-c030e8228bd882"></a>

### `framebuffer_get_format(framebuffer: RID) → int`

[rendering_device.cpp, строка 3756](../source/servers/9e25413e59aed0.html#f100)

Возвращает идентификатор формата буфера кадра, заданного RID `framebuffer`. Этот идентификатор гарантированно уникален для тех же форматов и не требует освобождения.

<a id="entry-2bc6e549d074ec"></a>

### `framebuffer_is_valid(framebuffer: RID) → bool`

[rendering_device.cpp, строка 3774](../source/servers/9e25413e59aed0.html#f102)

Модификаторы `const`

Возвращает `true`, если буфер кадра, указанный в RID `framebuffer`, действителен, в противном случае — `false`.

<a id="entry-32a8063c42b8b4"></a>

### `free_rid(rid: RID) → void`

[rendering_device.cpp, строка 7603](../source/servers/9e25413e59aed0.html#f211)

Пытается освободить объект в RenderingDevice. Чтобы избежать утечек памяти, это следует вызывать после использования объекта, поскольку управление памятью не происходит автоматически при прямом использовании RenderingDevice.

<a id="entry-6f65a9fb6246b3"></a>

### `full_barrier() → void`

[rendering_device.cpp, строка 7105](../source/servers/9e25413e59aed0.html#f185)

Этот метод ничего не даёт.

**deprecated** Барьеры автоматически вставляются RenderingDevice.

<a id="entry-a185c900f13642"></a>

### `get_captured_timestamp_cpu_time(index: int) → int`

[rendering_device.cpp, строка 8846](../source/servers/9e25413e59aed0.html#f260)

Модификаторы `const`

Возвращает временную метку в процессорном времени для шага рендеринга, указанного `index` (в микросекундах с момента запуска движка). См. также `get_captured_timestamp_gpu_time` и `capture_timestamp`.

<a id="entry-bedec8d983af72"></a>

### `get_captured_timestamp_gpu_time(index: int) → int`

[rendering_device.cpp, строка 8840](../source/servers/9e25413e59aed0.html#f259)

Модификаторы `const`

Возвращает временную метку в графическом процессоре для шага рендеринга, указанного `index` (в микросекундах с момента запуска движка). См. также `get_captured_timestamp_cpu_time` и `capture_timestamp`.

<a id="entry-14fc23d2838120"></a>

### `get_captured_timestamp_name(index: int) → String`

[rendering_device.cpp, строка 8852](../source/servers/9e25413e59aed0.html#f261)

Модификаторы `const`

Возвращает имя временной метки для шага рендеринга, указанного `index`. См. также `capture_timestamp`.

<a id="entry-8c3ac4e9c14062"></a>

### `get_captured_timestamps_count() → int`

[rendering_device.cpp, строка 8830](../source/servers/9e25413e59aed0.html#f257)

Модификаторы `const`

Возвращает общее количество временных меток (шагов рендеринга), доступных для профилирования.

<a id="entry-a0d0a1ae6f42e0"></a>

### `get_captured_timestamps_frame() → int`

[rendering_device.cpp, строка 8835](../source/servers/9e25413e59aed0.html#f258)

Модификаторы `const`

Возвращает индекс последнего отрисованного кадра, временные метки которого доступны для запроса.

<a id="entry-5ac32bbb8ad8d1"></a>

### `get_device_allocation_count() → int`

[rendering_device.cpp, строка 8818](../source/servers/9e25413e59aed0.html#f254)

Модификаторы `const`

Возвращает количество выделений, выполненных графическим процессором для внутренних структур драйвера.
Используется Vulkan только в отладочных сборках и может возвращать 0, если эта информация не отслеживается или неизвестна.

<a id="entry-5714289c75701a"></a>

### `get_device_allocs_by_object_type(type: int) → int`

[rendering_device.cpp, строка 8826](../source/servers/9e25413e59aed0.html#f256)

Модификаторы `const`

То же, что и `get_device_allocation_count`, но отфильтровано для заданного типа объекта.
Аргумент типа должен быть в диапазоне `[0; get_tracked_object_type_count - 1]`. Если `get_tracked_object_type_count` равен 0, то аргумент типа игнорируется и всегда возвращает 0.
Это используется только Vulkan в отладочных сборках и может возвращать 0, когда эта информация не отслеживается или неизвестна.

<a id="entry-c98db6853d0dd1"></a>

### `get_device_memory_by_object_type(type: int) → int`

[rendering_device.cpp, строка 8822](../source/servers/9e25413e59aed0.html#f255)

Модификаторы `const`

То же, что и `get_device_total_memory`, но отфильтровано для заданного типа объекта.
Аргумент типа должен быть в диапазоне `[0; get_tracked_object_type_count - 1]`. Если `get_tracked_object_type_count` равен 0, то аргумент типа игнорируется и всегда возвращает 0.
Это используется только Vulkan в отладочных сборках и может возвращать 0, когда эта информация не отслеживается или неизвестна.

<a id="entry-82aa3883993324"></a>

### `get_device_name() → String`

[rendering_device.cpp, строка 7840](../source/servers/9e25413e59aed0.html#f219)

Модификаторы `const`

Возвращает имя видеоадаптера (например, "GeForce GTX 1080/PCIe/SSE2"). Эквивалентно `RenderingServer.get_video_adapter_name`. См. также `get_device_vendor_name`.

<a id="entry-2df2e53a8d9b57"></a>

### `get_device_pipeline_cache_uuid() → String`

[rendering_device.cpp, строка 7860](../source/servers/9e25413e59aed0.html#f224)

Модификаторы `const`

Возвращает универсальный уникальный идентификатор для кэша конвейера. Он используется для кэширования файлов шейдеров на диске, что позволяет избежать перекомпиляции шейдеров при последующих запусках движка. Этот UUID зависит от модели видеокарты, а также от версии драйвера. Поэтому обновление графических драйверов сделает кэш шейдеров недействительным.

<a id="entry-c9badd8753d743"></a>

### `get_device_total_memory() → int`

[rendering_device.cpp, строка 8814](../source/servers/9e25413e59aed0.html#f253)

Модификаторы `const`

Возвращает, сколько байт использует графический процессор.
Используется только Vulkan в отладочных сборках и может возвращать 0, если эта информация не отслеживается или неизвестна.

<a id="entry-6e58a6329bcc7e"></a>

### `get_device_vendor_name() → String`

[rendering_device.cpp, строка 7836](../source/servers/9e25413e59aed0.html#f218)

Модификаторы `const`

Возвращает поставщика видеоадаптера (например, "NVIDIA Corporation"). Эквивалентно `RenderingServer.get_video_adapter_vendor`. См. также `get_device_name`.

<a id="entry-a5740bfb619c23"></a>

### `get_driver_allocation_count() → int`

[rendering_device.cpp, строка 8802](../source/servers/9e25413e59aed0.html#f250)

Модификаторы `const`

Возвращает количество выделений, выполненных драйвером GPU для внутренних структур драйвера.
Используется Vulkan только в отладочных сборках и может возвращать 0, если эта информация не отслеживается или неизвестна.

<a id="entry-262d9b4d6e228b"></a>

### `get_driver_allocs_by_object_type(type: int) → int`

[rendering_device.cpp, строка 8810](../source/servers/9e25413e59aed0.html#f252)

Модификаторы `const`

То же, что и `get_driver_allocation_count`, но отфильтровано для заданного типа объекта.
Аргумент типа должен быть в диапазоне `[0; get_tracked_object_type_count - 1]`. Если `get_tracked_object_type_count` равен 0, то аргумент типа игнорируется и всегда возвращает 0.
Это используется только Vulkan в отладочных сборках и может возвращать 0, когда эта информация не отслеживается или неизвестна.

<a id="entry-c8f8ba037d444f"></a>

### `get_driver_and_device_memory_report() → String`

[rendering_device.cpp, строка 8786](../source/servers/9e25413e59aed0.html#f246)

Модификаторы `const`

Возвращает строковый отчет в формате CSV, используя следующие методы:
- `get_tracked_object_name`
- `get_tracked_object_type_count`
- `get_driver_total_memory`
- `get_driver_allocation_count`
- `get_driver_memory_by_object_type`
- `get_driver_allocs_by_object_type`
- `get_device_total_memory`
- `get_device_allocation_count`
- `get_device_memory_by_object_type`
- `get_device_allocs_by_object_type`
Это используется только Vulkan в отладочных сборках. Godot также должен быть запущен с `--extra-gpu-memory-tracking` [command line argument](../manual/tutorials/editor/command_line_tutorial.html).

<a id="entry-43e35caf255b9b"></a>

### `get_driver_memory_by_object_type(type: int) → int`

[rendering_device.cpp, строка 8806](../source/servers/9e25413e59aed0.html#f251)

Модификаторы `const`

То же, что и `get_driver_total_memory`, но отфильтровано для заданного типа объекта.
Аргумент типа должен быть в диапазоне `[0; get_tracked_object_type_count - 1]`. Если `get_tracked_object_type_count` равен 0, то аргумент типа игнорируется и всегда возвращает 0.
Это используется только Vulkan в отладочных сборках и может возвращать 0, когда эта информация не отслеживается или неизвестна.

<a id="entry-7ed2c539026f62"></a>

### `get_driver_resource(resource: int, rid: RID, index: int) → int`

[rendering_device.cpp, строка 8714](../source/servers/9e25413e59aed0.html#f245)

Аргумент `resource` · Перечисление `RenderingDevice.DriverResource`

Возвращает уникальный ID идентификатор драйвера `resource` для указанного `rid`. Некоторые типы ресурсов драйвера игнорируют указанный `rid`. `index` всегда игнорируется, но должен быть указан в любом случае.

<a id="entry-c90f06b21c69d6"></a>

### `get_driver_total_memory() → int`

[rendering_device.cpp, строка 8798](../source/servers/9e25413e59aed0.html#f249)

Модификаторы `const`

Возвращает, сколько байтов драйвер GPU использует для внутренних структур драйвера.
Используется только Vulkan в отладочных сборках и может возвращать 0, если эта информация не отслеживается или неизвестна.

<a id="entry-40c25110b93560"></a>

### `get_frame_delay() → int`

[rendering_device.cpp, строка 8026](../source/servers/9e25413e59aed0.html#f230)

Модификаторы `const`

Возвращает количество кадров, хранящееся в графическом API. Более высокие значения приводят к более высокой задержке ввода, но с более стабильной пропускной способностью. Для основного [RenderingDevice](type-RenderingDevice.md) кадры циклически повторяются (обычно 3 с включенной тройной буферизацией V-Sync). Однако локальные [RenderingDevice](type-RenderingDevice.md) имеют только 1 кадр.

<a id="entry-3dc3911d29e989"></a>

### `get_memory_usage(type: int) → int`

[rendering_device.cpp, строка 8030](../source/servers/9e25413e59aed0.html#f231)

Модификаторы `const`

Аргумент `type` · Перечисление `RenderingDevice.MemoryType`

Возвращает использование памяти в байтах, соответствующих указанному `type`. При использовании Vulkan эта статистика рассчитывается с помощью [Vulkan Memory Allocator](https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator).

<a id="entry-c21803ff04bbb2"></a>

### `get_perf_report() → String`

[rendering_device.cpp, строка 1238](../source/servers/9e25413e59aed0.html#f39)

Модификаторы `const`

Возвращает строку с отчетом о производительности из прошлого кадра. Обновляет каждый кадр.

<a id="entry-13fe96422fc45e"></a>

### `get_tracked_object_name(type_index: int) → String`

[rendering_device.cpp, строка 8790](../source/servers/9e25413e59aed0.html#f247)

Модификаторы `const`

Возвращает имя типа объекта для заданного `type_index`. Это значение должно быть в диапазоне `[0; get_tracked_object_type_count - 1]`. Если `get_tracked_object_type_count` равен 0, то аргумент type игнорируется и всегда возвращает одну и ту же строку.
Возвращаемое значение важно, поскольку оно придает смысл типам, переданным в `get_driver_memory_by_object_type`, `get_driver_allocs_by_object_type`, `get_device_memory_by_object_type` и `get_device_allocs_by_object_type`. Примеры строк, которые он может возвращать (не исчерпывающие):
- DEVICE_MEMORY
- PIPELINE_CACHE
- SWAPCHAIN_KHR
- COMMAND_POOL
Таким образом, если, например, `get_tracked_object_name(5)` возвращает "COMMAND_POOL", затем `get_device_memory_by_object_type(5)` возвращает байты, используемые GPU для пулов команд. 
Это используется только Vulkan в отладочных сборках. Godot также должен быть запущен с `--extra-gpu-memory-tracking` [аргументом командной строки](../manual/tutorials/editor/command_line_tutorial.html).

<a id="entry-a1bda7d164a3b7"></a>

### `get_tracked_object_type_count() → int`

[rendering_device.cpp, строка 8794](../source/servers/9e25413e59aed0.html#f248)

Модификаторы `const`

Возвращает количество типов отслеживаемых объектов.
Используется только Vulkan в отладочных сборках. Godot также должен быть запущен с `--extra-gpu-memory-tracking` [аргументом командной строки](../manual/tutorials/editor/command_line_tutorial.html).

<a id="entry-3dfd8c28d3a75b"></a>

### `has_feature(feature: int) → bool`

[rendering_device.cpp, строка 9035](../source/servers/9e25413e59aed0.html#f266)

Модификаторы `const`

Аргумент `feature` · Перечисление `RenderingDevice.Features`

Возвращает `true`, если `feature` поддерживается графическим процессором.

<a id="entry-6088e152141c36"></a>

### `hit_sbt_create(raytracing_pipeline: RID, initial_hit_group_capacity: int) → RID`

[rendering_device.cpp, строка 647](../source/servers/9e25413e59aed0.html#f25)

Создает новую таблицу привязки шейдера попадания (SBT). Доступ к ней осуществляется по возвращаемому RID.
После завершения работы с RID вам потребуется освободить его с помощью метода `free_rid` объекта RenderingDevice.
Он будет освобожден автоматически при освобождении параметра `raytracing_pipeline`.
Размер таблицы привязки шейдера попадания изменяется по мере необходимости. Параметр `initial_hit_group_capacity` используется для выделения начальной памяти под блок.

**experimental** 

<a id="entry-927f848d0fff1d"></a>

### `hit_sbt_range_alloc(hit_sbt: RID, hit_group_count: int) → int`

[rendering_device.cpp, строка 705](../source/servers/9e25413e59aed0.html#f27)

Выделяет непрерывный диапазон записей SBT из `hit_sbt`.
Возвращаемое значение должно быть присвоено `RDAccelerationStructureInstance.hit_sbt_range`.
Во время трассировки лучей индекс группы попаданий вычисляется как:
	(индекс геометрии в `RDAccelerationStructureInstance.blas`)
	× (шаг SBT, используемый в `traceRayEXT`)
	+ (смещение SBT, используемое в `traceRayEXT`)
	+ (смещение диапазона)
`hit_group_count` должно быть достаточно большим, чтобы покрыть все записи SBT, которые могут быть проиндексированы этим уравнением. Обычно это соответствует:
	(количество геометрий в `RDAccelerationStructureInstance.blas`)
	× (шаг SBT, используемый в `traceRayEXT`)
Выделенный диапазон не инициализирован и должен быть заполнен с помощью `hit_sbt_range_update`.

**experimental** 

<a id="entry-810d02c4e9f8cf"></a>

### `hit_sbt_range_free(hit_sbt: RID, range: int) → int`

[rendering_device.cpp, строка 749](../source/servers/9e25413e59aed0.html#f28)

Перечисление результата `Error`

Освобождает диапазон SBT попаданий, ранее выделенный с помощью `hit_sbt_range_alloc`.
После освобождения диапазон не должен использоваться какой-либо структурой ускорения.

**experimental** 

<a id="entry-5403e2449f6a82"></a>

### `hit_sbt_range_update(hit_sbt: RID, range: int, offset: int, hit_group_indices: PackedInt32Array) → int`

[rendering_device.cpp, строка 812](../source/servers/9e25413e59aed0.html#f29)

Перечисление результата `Error`

Обновляет содержимое диапазона SBT попаданий.
`hit_group_indices` задаёт индексы в массиве групп попаданий, предоставленном в `raytracing_pipeline_create`.
Параметр `offset` определяет, с какого места в выделенном диапазоне начинается запись. Это позволяет выполнять частичные обновления диапазона. Однако полный диапазон должен быть полностью инициализирован перед использованием в диспетчеризации трассировки лучей.

**experimental** 

<a id="entry-aebde452991df5"></a>

### `hit_sbt_set_pipeline(hit_sbt: RID, raytracing_pipeline: RID) → int`

[rendering_device.cpp, строка 679](../source/servers/9e25413e59aed0.html#f26)

Перечисление результата `Error`

Устанавливает новый `raytracing_pipeline` для `hit_sbt`.
Новый конвейер должен быть надмножеством предыдущего. Существующие группы попаданий должны сохранять тот же порядок, а новые группы попаданий должны добавляться в конец. Это сохраняет существующие записи SBT.
Предыдущий конвейер должен оставаться действительным во время вызова.

**experimental** 

<a id="entry-82a78c3d91b28a"></a>

### `index_array_create(index_buffer: RID, index_offset: int, index_count: int) → RID`

[rendering_device.cpp, строка 4087](../source/servers/9e25413e59aed0.html#f110)

Создает новый массив индексов. Доступ к нему осуществляется по возвращаемому RID.
После завершения работы с RID вам потребуется освободить его с помощью `free_rid` объекта RenderingDevice.
Он будет освобожден автоматически при освобождении `index_buffer`.

<a id="entry-ec0a95f7bd4ffe"></a>

### `index_buffer_create(size_indices: int, format: int, data: PackedByteArray = PackedByteArray(), use_restart_indices: bool = false, creation_bits: int = 0) → RID`

[rendering_device.cpp, строка 4015](../source/servers/9e25413e59aed0.html#f109)

Аргумент `format` · Перечисление `RenderingDevice.IndexBufferFormat`

Аргумент `creation_bits` · Перечисление `RenderingDevice.BufferCreationBits` · Битовая маска `true`

Создает новый буфер индекса. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-720162cc296e5e"></a>

### `limit_get(limit: int) → int`

[rendering_device.cpp, строка 8857](../source/servers/9e25413e59aed0.html#f262)

Модификаторы `const`

Аргумент `limit` · Перечисление `RenderingDevice.Limit`

Возвращает значение указанного `limit`. Этот предел зависит от текущего графического оборудования (а иногда и от версии драйвера). Если указанный предел будет превышен, возникнут ошибки рендеринга.
Ограничения для различного графического оборудования можно найти в [База данных оборудования Vulkan](https://vulkan.gpuinfo.org/).

<a id="entry-1d3d401671fcd2"></a>

### `raytracing_list_begin() → int`

[rendering_device.cpp, строка 6377](../source/servers/9e25413e59aed0.html#f169)

Запускает список команд трассировки лучей. Возвращаемое значение должно передаваться в другие функции `raytracing_list_*`.
Нельзя создавать несколько списков трассировки одновременно; сначала необходимо завершить предыдущий список с помощью `raytracing_list_end`.
Простая операция трассировки лучей может выглядеть так (код не является полным примером):



```gdscript
var rd = RenderingDevice.new()
assert(rd.has_feature(RenderingDevice.SUPPORTS_RAYTRACING_PIPELINE))

# Создание BLAS для сетки.
var geometry = RDAccelerationStructureGeometry.new()
geometry.flags = RenderingDevice.ACCELERATION_STRUCTURE_GEOMETRY_OPAQUE_BIT
geometry.vertex_buffer = vertex_buffer
geometry.vertex_stride = 12
geometry.vertex_format = RenderingDevice.DATA_FORMAT_R32G32B32_SFLOAT
geometry.vertex_count = 3
geometry.index_buffer = index_buffer
geometry.index_count = 3
geometries.push_back(geometry)

blas = rd.blas_create([geometry], 0)

# Создание TLAS.
tlas = rd.tlas_create(1, 0)

# Построение структур ускорения.
rd.blas_build(blas)

var instance = RDAccelerationStructureInstance.new()
instance.blas = blas

instance.hit_sbt_range = rd.hit_sbt_range_alloc(hit_sbt, 1)
rd.hit_sbt_range_update(hit_sbt, instance.hit_sbt_range, 0, [0])

rd.tlas_build(tlas, [instance])

var raylist = rd.raytracing_list_begin()

# Привязка конвейера и униформы.
rd.raytracing_list_bind_raytracing_pipeline(raylist, raytracing_pipeline)
rd.raytracing_list_bind_uniform_set(raylist, uniform_set, 0)

# Трассировка лучей.
var width = get_viewport().size.x
var height = get_viewport().size.y
rd.raytracing_list_trace_rays(raylist, 0, hit_sbt, width, height, 1)

rd.raytracing_list_end()
```

**experimental** 

<a id="entry-1064c1bdc8df8b"></a>

### `raytracing_list_bind_raytracing_pipeline(raytracing_list: int, raytracing_pipeline: RID) → void`

[rendering_device.cpp, строка 6393](../source/servers/9e25413e59aed0.html#f170)

Привязывает `raytracing_pipeline` к указанному `raytracing_list`.

**experimental** 

<a id="entry-5b8373ed7b213e"></a>

### `raytracing_list_bind_uniform_set(raytracing_list: int, uniform_set: RID, set_index: int) → void`

[rendering_device.cpp, строка 6473](../source/servers/9e25413e59aed0.html#f171)

Привязывает `uniform_set` к этому `raytracing_list`.

**experimental** 

<a id="entry-1ed0bfeb9c4b6a"></a>

### `raytracing_list_end() → void`

[rendering_device.cpp, строка 6640](../source/servers/9e25413e59aed0.html#f174)

Завершает список команд трассировки, созданный с помощью методов `raytracing_*`.

**experimental** 

<a id="entry-8b3140deba380e"></a>

### `raytracing_list_set_push_constant(raytracing_list: int, buffer: PackedByteArray, size_bytes: int) → void`

[rendering_device.cpp, строка 6506](../source/servers/9e25413e59aed0.html#f172)

Устанавливает данные константы push в `buffer` для указанного `raytracing_list`. Шейдер определяет, как используются эти двоичные данные. Размер буфера в байтах также должен быть указан в `size_bytes` (его можно получить, вызвав метод `PackedByteArray.size` для переданного `buffer`).

**experimental** 

<a id="entry-2934d2ff7f323b"></a>

### `raytracing_list_trace_rays(raytracing_list: int, raygen_shader_index: int, hit_sbt: RID, width: int, height: int, depth: int) → void`

[rendering_device.cpp, строка 6530](../source/servers/9e25413e59aed0.html#f173)

Инициализирует диспетчеризацию трассировки лучей для `raytracing_list`, запуская `width` × `height` × `depth` лучей.
`raygen_shader_index` выбирает шейдер генерации лучей из конвейера, привязанного с помощью `raytracing_list_bind_raytracing_pipeline`.
`hit_sbt` должен использовать тот же конвейер, который привязан к `raytracing_list`.

**experimental** 

<a id="entry-ea5429f371534d"></a>

### `raytracing_pipeline_create(raygen_shaders: RDPipelineShader[], miss_shaders: RDPipelineShader[], hit_groups: RDHitGroup[], max_trace_recursion_depth: int) → RID`

[rendering_device.cpp, строка 5142](../source/servers/9e25413e59aed0.html#f130)

Создаёт новый конвейер трассировки лучей. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID его необходимо освободить с помощью метода RenderingDevice `free_rid`.
Каждый шейдер должен предоставлять требуемую стадию. Все стадии должны использовать совместимые макеты конвейера. Конвейер выбирает необходимую стадию из каждого шейдера.
Порядок ввода определяет стабильные индексы, используемые API:
- `raygen_shaders` индексируется в `raytracing_list_trace_rays`.
- `miss_shaders` индексируется в `traceRayEXT`.
- `hit_groups` индексируется в `hit_sbt_range_update`.

**experimental** 

<a id="entry-b106dea3d00935"></a>

### `raytracing_pipeline_is_valid(raytracing_pipeline: RID) → bool`

[rendering_device.cpp, строка 5348](../source/servers/9e25413e59aed0.html#f135)

Возвращает `true`, если конвейер трассировки, указанный в `raytracing_pipeline` RID, действителен, в противном случае `false`.

**experimental** 

<a id="entry-efa07d663bcf48"></a>

### `render_pipeline_create(shader: RID, framebuffer_format: int, vertex_format: int, primitive: int, rasterization_state: RDPipelineRasterizationState, multisample_state: RDPipelineMultisampleState, stencil_state: RDPipelineDepthStencilState, color_blend_state: RDPipelineColorBlendState, dynamic_state_flags: int = 0, for_render_pass: int = 0, specialization_constants: RDPipelineSpecializationConstant[] = []) → RID`

[rendering_device.cpp, строка 4822](../source/servers/9e25413e59aed0.html#f125)

Аргумент `primitive` · Перечисление `RenderingDevice.RenderPrimitive`

Аргумент `dynamic_state_flags` · Перечисление `RenderingDevice.PipelineDynamicStateFlags` · Битовая маска `true`

Создает новый конвейер рендеринга. Доступ к нему осуществляется по возвращаемому RID.
После завершения работы с вашим RID вам потребуется освободить его, используя `free_rid` объекта RenderingDevice.
Он будет освобожден автоматически при освобождении `shader`.

<a id="entry-849aa03707e69d"></a>

### `render_pipeline_is_valid(render_pipeline: RID) → bool`

[rendering_device.cpp, строка 5015](../source/servers/9e25413e59aed0.html#f126)

Возвращает `true`, если конвейер рендеринга, указанный в `render_pipeline` RID, действителен, в противном случае `false`.

<a id="entry-f5d21a0762194b"></a>

### `sampler_create(state: RDSamplerState) → RID`

[rendering_device.cpp, строка 3794](../source/servers/9e25413e59aed0.html#f104)

Создает новый сэмплер. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-77a3fae0837c18"></a>

### `sampler_is_format_supported_for_filter(format: int, sampler_filter: int) → bool`

[rendering_device.cpp, строка 3813](../source/servers/9e25413e59aed0.html#f105)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingDevice.DataFormat`

Аргумент `sampler_filter` · Перечисление `RenderingDevice.SamplerFilter`

Возвращает `true`, если реализация поддерживает использование текстуры `format` с заданным `sampler_filter`.

<a id="entry-30ae00b422b568"></a>

### `screen_get_framebuffer_format(screen: int = 0) → int`

[rendering_device.cpp, строка 5452](../source/servers/9e25413e59aed0.html#f142)

Модификаторы `const`

Возвращает формат буфера кадра заданного экрана.
**Примечание:** Только основной [RenderingDevice](type-RenderingDevice.md), возвращаемый `RenderingServer.get_rendering_device`, имеет формат. При вызове на локальном [RenderingDevice](type-RenderingDevice.md) этот метод выводит ошибку и возвращает `INVALID_ID`.

<a id="entry-299cf4b021f3f1"></a>

### `screen_get_height(screen: int = 0) → int`

[rendering_device.cpp, строка 5435](../source/servers/9e25413e59aed0.html#f140)

Модификаторы `const`

Возвращает высоту окна, соответствующую графическому API-контексту для заданного идентификатора окна (в пикселях). Несмотря на то, что параметр назван `screen`, он возвращает размер *window*. См. также `screen_get_width`.
**Примечание:** Только основной [RenderingDevice](type-RenderingDevice.md), возвращаемый `RenderingServer.get_rendering_device`, имеет высоту. При вызове на локальном [RenderingDevice](type-RenderingDevice.md) этот метод выводит ошибку и возвращает `INVALID_ID`.

<a id="entry-7cc08454529172"></a>

### `screen_get_width(screen: int = 0) → int`

[rendering_device.cpp, строка 5427](../source/servers/9e25413e59aed0.html#f139)

Модификаторы `const`

Возвращает ширину окна, соответствующую графическому API-контексту для заданного идентификатора окна (в пикселях). Несмотря на то, что параметр назван `screen`, он возвращает размер *window*. См. также `screen_get_height`.
**Примечание:** Только основной [RenderingDevice](type-RenderingDevice.md), возвращаемый `RenderingServer.get_rendering_device`, имеет ширину. При вызове на локальном [RenderingDevice](type-RenderingDevice.md) этот метод выводит ошибку и возвращает `INVALID_ID`.

<a id="entry-442a721c51da1c"></a>

### `set_resource_name(id: RID, name: String) → void`

[rendering_device.cpp, строка 7753](../source/servers/9e25413e59aed0.html#f213)

Устанавливает имя ресурса для `id` на `name`. Это используется для отладки с помощью сторонних инструментов, таких как [RenderDoc](https://renderdoc.org/).
Можно назвать следующие типы ресурсов: текстура, сэмплер, буфер вершин, буфер индексов, униформный буфер, буфер текстур, буфер хранения, униформный буфер набора, шейдер, конвейер рендеринга и вычислительный конвейер. Кадровые буферы не могут быть названы. Попытка назвать несовместимый тип ресурса приведет к ошибке.
**Примечание:** Имена ресурсов задаются только тогда, когда движок работает в режиме verbose (`OS.is_stdout_verbose` = `true`) или при использовании сборки движка, скомпилированной с опцией `dev_mode=yes` SCons. Для работы именованных ресурсов графический драйвер также должен поддерживать расширение Vulkan `VK_EXT_DEBUG_UTILS_EXTENSION_NAME`.

<a id="entry-d5a1c7acf4d83b"></a>

### `shader_compile_binary_from_spirv(spirv_data: RDShaderSPIRV, name: String = "") → PackedByteArray`

[rendering_device.cpp, строка 4152](../source/servers/9e25413e59aed0.html#f112)

Компилирует двоичный шейдер из `spirv_data` и возвращает скомпилированные двоичные данные как [PackedByteArray](type-PackedByteArray.md). Этот скомпилированный шейдер специфичен для используемой модели GPU и версии драйвера; он не будет работать на других моделях GPU или даже на других версиях драйверов. См. также `shader_compile_spirv_from_source`.
`name` — необязательное понятное человеку имя, которое можно дать скомпилированному шейдеру в организационных целях.

<a id="entry-9a34b19fe4af81"></a>

### `shader_compile_spirv_from_source(shader_source: RDShaderSource, allow_cache: bool = true) → RDShaderSPIRV`

[rendering_device.cpp, строка 228](../source/servers/9e25413e59aed0.html#f12)

Компилирует SPIR-V из исходного кода шейдера в `shader_source` и возвращает SPIR-V как [RDShaderSPIRV](type-RDShaderSPIRV.md). Этот шейдер на промежуточном языке переносим между различными моделями видеокарт и версиями драйверов, но не может быть запущен непосредственно видеокартами, пока не будет скомпилирован в двоичный шейдер с помощью `shader_compile_binary_from_spirv`.
Если `allow_cache` имеет значение `true`, используется кэш шейдера, сгенерированный Godot. Это позволяет избежать потенциально длительного этапа компиляции шейдера, если шейдер уже находится в кэше. Если `allow_cache` имеет значение `false`, кэш шейдера Godot игнорируется, и шейдер всегда будет перекомпилироваться.

<a id="entry-bb95d0a3315a9d"></a>

### `shader_create_from_bytecode(binary_data: PackedByteArray, placeholder_rid: RID = RID()) → RID`

[rendering_device.cpp, строка 4164](../source/servers/9e25413e59aed0.html#f113)

Создает новый экземпляр шейдера из скомпилированного двоичного шейдера. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice. См. также `shader_compile_binary_from_spirv` и `shader_create_from_spirv`.

<a id="entry-ea916432637cf7"></a>

### `shader_create_from_spirv(spirv_data: RDShaderSPIRV, name: String = "") → RID`

[rendering_device.cpp, строка 242](../source/servers/9e25413e59aed0.html#f13)

Создает новый экземпляр шейдера из промежуточного кода SPIR-V. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice. См. также `shader_compile_spirv_from_source` и `shader_create_from_bytecode`.

<a id="entry-1873550f71b202"></a>

### `shader_create_placeholder() → RID`

[rendering_device.cpp, строка 4280](../source/servers/9e25413e59aed0.html#f116)

Создайте RID-заполнитель, выделив RID без его инициализации для использования в `shader_create_from_bytecode`. Это позволяет вам создать RID для шейдера и передать его, но отложить компиляцию шейдера на более позднее время.

<a id="entry-be68a21e219006"></a>

### `shader_get_vertex_input_attribute_mask(shader: RID) → int`

[rendering_device.cpp, строка 4287](../source/servers/9e25413e59aed0.html#f117)

Возвращает внутреннюю входную маску вершин. Внутри входная маска вершин представляет собой беззнаковое целое число, состоящее из местоположений (указанных в GLSL через `layout(location = ...)`) входных переменных (указанных в GLSL ключевым словом `in`).

<a id="entry-937f80d415dea5"></a>

### `storage_buffer_create(size_bytes: int, data: PackedByteArray = PackedByteArray(), usage: int = 0, creation_bits: int = 0) → RID`

[rendering_device.cpp, строка 1448](../source/servers/9e25413e59aed0.html#f47)

Аргумент `usage` · Перечисление `RenderingDevice.StorageBufferUsage` · Битовая маска `true`

Аргумент `creation_bits` · Перечисление `RenderingDevice.BufferCreationBits` · Битовая маска `true`

Создает [буфер хранения](https://vkguide.dev/docs/chapter-4/storage_buffers/) с указанными `data` и `usage`. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-0cee7754d9fb03"></a>

### `submit() → void`

[rendering_device.cpp, строка 7884](../source/servers/9e25413e59aed0.html#f227)

Выталкивает буферы команд настройки кадра и отрисовки, затем отмечает локальное устройство как обрабатывающее в данный момент (что позволяет вызывать `sync`).
**Примечание:** Доступно только в локальных RenderingDevices.

<a id="entry-2ea02b3cdb7f9c"></a>

### `sync() → void`

[rendering_device.cpp, строка 7894](../source/servers/9e25413e59aed0.html#f228)

Запускает синхронизацию между ЦП и ГП, что может потребоваться в определенных случаях. Вызывайте это только при необходимости, так как синхронизация ЦП-ГП имеет стоимость производительности.
**Примечание:** Доступно только в локальных RenderingDevices.
**Примечание:** `sync` может быть вызван только после `submit`.

<a id="entry-fc160e4748691c"></a>

### `texture_buffer_create(size_bytes: int, format: int, data: PackedByteArray = PackedByteArray()) → RID`

[rendering_device.cpp, строка 1504](../source/servers/9e25413e59aed0.html#f48)

Аргумент `format` · Перечисление `RenderingDevice.DataFormat`

Создает новый буфер текстуры. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-aba7d574a1d4ac"></a>

### `texture_clear(texture: RID, color: Color, base_mipmap: int, mipmap_count: int, base_layer: int, layer_count: int) → int`

[rendering_device.cpp, строка 3119](../source/servers/9e25413e59aed0.html#f82)

Перечисление результата `Error`

Очищает указанный `texture`, заменяя все его пиксели указанным `color`. `base_mipmap` и `mipmap_count` определяют, какие mip-карты текстуры затронуты этой операцией очистки, в то время как `base_layer` и `layer_count` определяют, какие слои 3D-текстуры (или массива текстур) затронуты этой операцией очистки. Для 2D-текстур (которые имеют только один слой по замыслу), `base_layer` должен быть `0`, а `layer_count` должен быть `1`.
**Примечание:** `texture` нельзя очистить, пока создается список отрисовки, который использует его как часть буфера кадра. Убедитесь, что список отрисовки финализирован (и что текстура цвета/глубины, использующая его, не установлена на `FINAL_ACTION_CONTINUE`), чтобы очистить эту текстуру.

<a id="entry-9efb9dd230861c"></a>

### `texture_copy(from_texture: RID, to_texture: RID, from_pos: Vector3, to_pos: Vector3, size: Vector3, src_mipmap: int, dst_mipmap: int, src_layer: int, dst_layer: int) → int`

[rendering_device.cpp, строка 2959](../source/servers/9e25413e59aed0.html#f78)

Перечисление результата `Error`

Копирует `from_texture` в `to_texture` с указанными координатами `from_pos`, `to_pos` и `size`. Ось Z `from_pos`, `to_pos` и `size` должна быть `0` для 2-мерных текстур. Исходные и целевые mip-карты/слои также должны быть указаны, причем эти параметры будут `0` для текстур без mip-карт или однослойных текстур. Возвращает `@GlobalScope.OK`, если копирование текстуры прошло успешно, или `@GlobalScope.ERR_INVALID_PARAMETER` в противном случае.
**Примечание:** Текстуру `from_texture` нельзя копировать, пока создается список отрисовки, который использует ее как часть буфера кадра. Убедитесь, что список отрисовки финализирован (и что текстура цвета/глубины, использующая его, не установлена на `FINAL_ACTION_CONTINUE`), чтобы скопировать эту текстуру.
**Примечание:** `from_texture` требует извлечения `TEXTURE_USAGE_CAN_COPY_FROM_BIT`.
**Примечание:** `to_texture` не может быть скопирован, пока создается список отрисовки, использующий его как часть буфера кадра. Убедитесь, что список отрисовки финализирован (и что текстура цвета/глубины, использующая его, не установлена на `FINAL_ACTION_CONTINUE`), чтобы скопировать эту текстуру.
**Примечание:** `to_texture` требует извлечения `TEXTURE_USAGE_CAN_COPY_TO_BIT`.
**Примечание:** `from_texture` и `to_texture` должны быть одного типа (цвет или глубина).

<a id="entry-d031121e687f2e"></a>

### `texture_create(format: RDTextureFormat, view: RDTextureView, data: PackedByteArray[] = []) → RID`

[rendering_device.cpp, строка 1548](../source/servers/9e25413e59aed0.html#f49)

Создаёт новую текстуру. Доступ к ней осуществляется по возвращаемому RID.
После завершения работы с RID необходимо освободить RID с помощью метода `free_rid` объекта RenderingDevice.
**Примечание:** `data` принимает [Array](type-Array.md) из [PackedByteArray](type-PackedByteArray.md). Для типов `TEXTURE_TYPE_1D`, `TEXTURE_TYPE_2D` и `TEXTURE_TYPE_3D` этот массив должен содержать только один элемент — [PackedByteArray](type-PackedByteArray.md), содержащий все данные текстуры. Для типов `_ARRAY` и `_CUBE` длина должна быть равна количеству `RDTextureFormat.array_layers` в `format`.
**Примечание:** Не путать с `RenderingServer.texture_2d_create`, который создает специфичный для Godot ресурс [Texture2D](type-Texture2D.md), а не собственный тип текстуры графического API.

<a id="entry-90caf973f1033f"></a>

### `texture_create_from_extension(type: int, format: int, samples: int, usage_flags: int, image: int, width: int, height: int, depth: int, layers: int, mipmaps: int = 1) → RID`

[rendering_device.cpp, строка 1854](../source/servers/9e25413e59aed0.html#f51)

Аргумент `type` · Перечисление `RenderingDevice.TextureType`

Аргумент `format` · Перечисление `RenderingDevice.DataFormat`

Аргумент `samples` · Перечисление `RenderingDevice.TextureSamples`

Аргумент `usage_flags` · Перечисление `RenderingDevice.TextureUsageBits` · Битовая маска `true`

Возвращает RID для существующего `image` (`VkImage`) с заданными `type`, `format`, `samples`, `usage_flags`, `width`, `height`, `depth`, `layers` и `mipmaps`. Это можно использовать, чтобы разрешить Godot выполнять рендеринг на сторонних изображениях.

<a id="entry-ab37bb5d17f9c7"></a>

### `texture_create_shared(view: RDTextureView, with_texture: RID) → RID`

[rendering_device.cpp, строка 1768](../source/servers/9e25413e59aed0.html#f50)

Создаёт общую текстуру, используя указанный параметр `view` и информацию о текстуре из параметра `with_texture`.
Этот параметр будет автоматически освобождён при освобождении параметра `with_texture`.

<a id="entry-c1a96796285870"></a>

### `texture_create_shared_from_slice(view: RDTextureView, with_texture: RID, layer: int, mipmap: int, mipmaps: int = 1, slice_type: int = 0) → RID`

[rendering_device.cpp, строка 1896](../source/servers/9e25413e59aed0.html#f52)

Аргумент `slice_type` · Перечисление `RenderingDevice.TextureSliceType`

Создает общую текстуру, используя указанный параметр `view` и информацию о текстуре из параметров `layer` и `mipmap` параметра `with_texture`. Количество включенных мипмапов из исходной текстуры можно контролировать с помощью параметра `mipmaps`. Актуально только для текстур с несколькими слоями, таких как 3D-текстуры, массивы текстур и кубические карты. Для однослойных текстур используйте `texture_create_shared`.
Для 2D-текстур (которые имеют только один слой) параметр `layer` должен быть равен `0`.
**Примечание:** Разделение на слои поддерживается только для 2D-массивов текстур, а не для 3D-текстур или кубических карт.
Этот параметр будет автоматически освобожден при освобождении параметра `with_texture`.

<a id="entry-b319b3b5cac6f6"></a>

### `texture_get_data(texture: RID, layer: int) → PackedByteArray`

[rendering_device.cpp, строка 2673](../source/servers/9e25413e59aed0.html#f71)

Возвращает данные `texture` для указанного `layer` в виде необработанных двоичных данных. Для 2D-текстур (с одним слоем) `layer` должен быть равен `0`.
**Примечание:** `texture` невозможно получить, пока создаётся список отрисовки, использующий его как часть буфера кадра. Убедитесь, что список отрисовки завершен (и что используемая им текстура цвета/глубины не установлена в `FINAL_ACTION_CONTINUE`), чтобы получить эту текстуру. В противном случае выводится ошибка и возвращается пустой [PackedByteArray](type-PackedByteArray.md).
**Примечание:** `texture` требует получения `TEXTURE_USAGE_CAN_COPY_FROM_BIT`. В противном случае выводится ошибка и возвращается пустой [PackedByteArray](type-PackedByteArray.md).
**Примечание:** Этот метод блокирует работу графического процессора до тех пор, пока данные не будут получены. Альтернативный метод, возвращающий данные более производительным способом, описан в `texture_get_data_async`.

<a id="entry-eeb97b15fda8e1"></a>

### `texture_get_data_async(texture: RID, layer: int, callback: Callable) → int`

[rendering_device.cpp, строка 2792](../source/servers/9e25413e59aed0.html#f72)

Перечисление результата `Error`

Асинхронная версия `texture_get_data`. RenderingDevice вызовет `callback` в определенном количестве кадров с данными, которые были у текстуры на момент запроса.
**Примечание:** На данный момент задержка соответствует количеству кадров, указанному `ProjectSettings.rendering/rendering_device/vsync/frame_queue_size`.
**Примечание:** Загрузка больших текстур может иметь непомерно высокую стоимость для реального времени даже при использовании асинхронного метода из-за ограничений пропускной способности оборудования. При работе с большими ресурсами вы можете настроить такие параметры, как `ProjectSettings.rendering/rendering_device/staging_buffer/texture_download_region_size_px` и `ProjectSettings.rendering/rendering_device/staging_buffer/block_size_kb`, чтобы улучшить скорость передачи за счет дополнительной памяти.


```
func _texture_get_data_callback(array):
	value = array.decode_u32(0)

...

rd.texture_get_data_async(texture, 0, _texture_get_data_callback)
```

<a id="entry-2667cc7f34daac"></a>

### `texture_get_format(texture: RID) → RDTextureFormat`

[rendering_device.cpp, строка 2921](../source/servers/9e25413e59aed0.html#f75)

Возвращает формат данных, использованный для создания этой текстуры.

<a id="entry-b04e571ecb831c"></a>

### `texture_get_native_handle(texture: RID) → int`

[rendering_device.cpp, строка 2954](../source/servers/9e25413e59aed0.html#f77)

Возвращает внутренний графический дескриптор для этого объекта текстуры. Для использования при взаимодействии со сторонними API, в основном с GDExtension.
**Примечание:** Эта функция возвращает `uint64_t`, который внутренне сопоставляется с `GLuint` (OpenGL) или `VkImage` (Vulkan).

**deprecated** Вместо этого используйте `get_driver_resource` с `DRIVER_RESOURCE_TEXTURE`.

<a id="entry-83b76c368ae83a"></a>

### `texture_is_discardable(texture: RID) → bool`

[rendering_device.cpp, строка 3110](../source/servers/9e25413e59aed0.html#f81)

Возвращает `true`, если `texture` можно отбросить, `false` в противном случае. См. [RDTextureFormat](type-RDTextureFormat.md) или `texture_set_discardable`.

<a id="entry-6cdc25006847a3"></a>

### `texture_is_format_supported_for_usage(format: int, usage_flags: int) → bool`

[rendering_device.cpp, строка 3145](../source/servers/9e25413e59aed0.html#f83)

Модификаторы `const`

Аргумент `format` · Перечисление `RenderingDevice.DataFormat`

Аргумент `usage_flags` · Перечисление `RenderingDevice.TextureUsageBits` · Битовая маска `true`

Возвращает `true`, если указанный `format` поддерживается для заданных `usage_flags`, в противном случае `false`.

<a id="entry-d4934a702c4025"></a>

### `texture_is_shared(texture: RID) → bool`

[rendering_device.cpp, строка 2907](../source/servers/9e25413e59aed0.html#f73)

Возвращает `true`, если `texture` является общей, `false` в противном случае. См. [RDTextureView](type-RDTextureView.md).

<a id="entry-cf5f520e3b8994"></a>

### `texture_is_valid(texture: RID) → bool`

[rendering_device.cpp, строка 2915](../source/servers/9e25413e59aed0.html#f74)

Возвращает `true`, если `texture` действителен, в противном случае `false`.

<a id="entry-b7936148860dc8"></a>

### `texture_resolve_multisample(from_texture: RID, to_texture: RID) → int`

[rendering_device.cpp, строка 3040](../source/servers/9e25413e59aed0.html#f79)

Перечисление результата `Error`

Разрешает текстуру `from_texture` на `to_texture` с включенным сглаживанием multisample. Это необходимо использовать при рендеринге буфера кадра для работы MSAA. Возвращает `@GlobalScope.OK` в случае успеха, `@GlobalScope.ERR_INVALID_PARAMETER` в противном случае.
**Примечание:** Текстуры `from_texture` и `to_texture` должны иметь одинаковый размер, формат и тип (цвет или глубина).
**Примечание:** `from_texture` нельзя копировать, пока создается список отрисовки, который использует его как часть буфера кадра. Убедитесь, что список отрисовки финализирован (и что текстура цвета/глубины, использующая его, не установлена на `FINAL_ACTION_CONTINUE`), чтобы разрешить эту текстуру.
**Примечание:** `from_texture` требует получения `TEXTURE_USAGE_CAN_COPY_FROM_BIT`.
**Примечание:** `from_texture` должен быть мультисэмплированным и также должен быть 2D (или частью 3D/cubemap текстуры).
**Примечание:** `to_texture` нельзя копировать, пока создается список отрисовки, который использует его как часть буфера кадра. Убедитесь, что список отрисовки финализирован (и что текстура цвета/глубины, использующая его, не установлена на `FINAL_ACTION_CONTINUE`), чтобы разрешить эту текстуру.
**Примечание:** Текстура `to_texture` требует получения `TEXTURE_USAGE_CAN_COPY_TO_BIT`.
**Примечание:** Текстура `to_texture` не должна **** быть мультисэмплированной и должна быть 2D (или фрагментом 3D/кубической текстуры).

<a id="entry-799238fe3b5bc4"></a>

### `texture_set_discardable(texture: RID, discardable: bool) → void`

[rendering_device.cpp, строка 3093](../source/servers/9e25413e59aed0.html#f80)

Обновляет свойство discardable `texture`.
Если текстура является discardable, ее содержимое не нужно сохранять между кадрами. Этот флаг имеет значение только тогда, когда текстура используется в качестве цели в списке отрисовки.
Эта информация используется [RenderingDevice](type-RenderingDevice.md) для определения того, можно ли отбросить содержимое текстуры, что исключает ненужные записи в память и повышает производительность.

<a id="entry-c7dd81ef18a4d5"></a>

### `texture_update(texture: RID, layer: int, data: PackedByteArray) → int`

[rendering_device.cpp, строка 2254](../source/servers/9e25413e59aed0.html#f60)

Перечисление результата `Error`

Обновляет данные текстуры новыми данными, заменяя предыдущие данные на месте. Обновленные данные текстуры должны иметь те же размеры и формат. Для 2D-текстур (которые имеют только один слой) `layer` должен быть `0`. Возвращает `@GlobalScope.OK`, если обновление прошло успешно, `@GlobalScope.ERR_INVALID_PARAMETER` в противном случае.
**Примечание:** Обновление текстур запрещено во время создания списка отрисовки или вычисления.
**Примечание:** Существующая `texture` не может быть обновлена, пока создается список отрисовки, который использует ее как часть буфера кадра. Убедитесь, что список отрисовки финализирован (и что текстура цвета/глубины, использующая его, не установлена на `FINAL_ACTION_CONTINUE`), чтобы обновить эту текстуру. 
**Примечание:** Для существующей `texture` требуется, чтобы `TEXTURE_USAGE_CAN_UPDATE_BIT` была обновляемой.

<a id="entry-5a08e09c6d2456"></a>

### `tlas_build(tlas: RID, instances: RDAccelerationStructureInstance[]) → int`

[rendering_device.cpp, строка 467](../source/servers/9e25413e59aed0.html#f21)

Перечисление результата `Error`

Строит `tlas`. Содержимое предыдущих построений отбрасывается.
Любая BLAS, предоставленная через член `RDAccelerationStructureInstance.blas`, должна быть уже построена с помощью метода `blas_build`.
Количество экземпляров может быть равно или меньше максимального количества экземпляров, указанного в методе `tlas_create`.
**Примечание:** Освобождение или перестроение любой из предоставленных BLAS после этого метода делает TLAS недействительным и требует его перестроения.

**experimental** 

<a id="entry-f2b297046d1458"></a>

### `tlas_create(max_instance_count: int, flags: int) → RID`

[rendering_device.cpp, строка 424](../source/servers/9e25413e59aed0.html#f19)

Аргумент `flags` · Перечисление `RenderingDevice.AccelerationStructureFlagBits` · Битовая маска `true`

Создает новую структуру ускорения верхнего уровня (TLAS). К ней можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID его необходимо освободить с помощью метода RenderingDevice `free_rid`.

**experimental** 

<a id="entry-3b2d308b5e0653"></a>

### `uniform_buffer_create(size_bytes: int, data: PackedByteArray = PackedByteArray(), creation_bits: int = 0) → RID`

[rendering_device.cpp, строка 4299](../source/servers/9e25413e59aed0.html#f118)

Аргумент `creation_bits` · Перечисление `RenderingDevice.BufferCreationBits` · Битовая маска `true`

Создает новый унифицированный буфер. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-5f866cf87ada5c"></a>

### `uniform_set_create(uniforms: RDUniform[], shader: RID, shader_set: int) → RID`

[rendering_device.cpp, строка 4364](../source/servers/9e25413e59aed0.html#f121)

Создает новый набор униформ. Доступ к нему осуществляется по возвращаемому RID.
После завершения работы с RID вам потребуется освободить его с помощью `free_rid` объекта RenderingDevice.
Он будет освобожден автоматически при освобождении `shader` или любого из RID в `uniforms`.

<a id="entry-2484224fb5941d"></a>

### `uniform_set_is_valid(uniform_set: RID) → bool`

[rendering_device.cpp, строка 4799](../source/servers/9e25413e59aed0.html#f122)

Проверяет, является ли `uniform_set` допустимым, т.е. принадлежит ли он кому-либо.

<a id="entry-b62a3522d51801"></a>

### `vertex_array_create(vertex_count: int, vertex_format: int, src_buffers: RID[], offsets: PackedInt64Array = PackedInt64Array()) → RID`

[rendering_device.cpp, строка 3928](../source/servers/9e25413e59aed0.html#f108)

Создает вершинный массив на основе указанных буферов. При желании для каждого буфера можно определить `offsets` (в байтах).
После завершения работы с RID вам потребуется освободить его, используя метод `free_rid` объекта RenderingDevice.
Он будет освобожден автоматически при освобождении любого из `src_buffers`.

<a id="entry-13b716c920595a"></a>

### `vertex_buffer_create(size_bytes: int, data: PackedByteArray = PackedByteArray(), creation_bits: int = 0) → RID`

[rendering_device.cpp, строка 3825](../source/servers/9e25413e59aed0.html#f106)

Аргумент `creation_bits` · Перечисление `RenderingDevice.BufferCreationBits` · Битовая маска `true`

Создает новый буфер вершин. К нему можно получить доступ с помощью возвращаемого RID.
После завершения работы с RID вам нужно будет освободить RID с помощью метода `free_rid` RenderingDevice.

<a id="entry-c19cdfccd81ef7"></a>

### `vertex_format_create(vertex_descriptions: RDVertexAttribute[]) → int`

[rendering_device.cpp, строка 3871](../source/servers/9e25413e59aed0.html#f107)

Создает новый формат вершины с указанным `vertex_descriptions`. Возвращает уникальный идентификатор формата вершины, соответствующий вновь созданному формату вершины.

## Константы и перечисления

<a id="entry-6e7b2d37aeb10c"></a>

### `DEVICE_TYPE_OTHER`

Значение `0` · Перечисление `DeviceType`

Тип устройства рендеринга не соответствует ни одному из других значений перечисления или неизвестен.

<a id="entry-9f5d76e33fa377"></a>

### `DEVICE_TYPE_INTEGRATED_GPU`

Значение `1` · Перечисление `DeviceType`

Устройство рендеринга — это интегрированный графический процессор, который обычно *(но не всегда)* медленнее, чем выделенные графические процессоры (`DEVICE_TYPE_DISCRETE_GPU`). На Android и iOS тип устройства рендеринга всегда считается `DEVICE_TYPE_INTEGRATED_GPU`.

<a id="entry-d78757ed9f450f"></a>

### `DEVICE_TYPE_DISCRETE_GPU`

Значение `2` · Перечисление `DeviceType`

Устройство рендеринга — это выделенный графический процессор, который обычно *(но не всегда)* быстрее интегрированных графических процессоров (`DEVICE_TYPE_INTEGRATED_GPU`).

<a id="entry-72c73e8a7622c1"></a>

### `DEVICE_TYPE_VIRTUAL_GPU`

Значение `3` · Перечисление `DeviceType`

Устройство рендеринга — это эмулированный GPU в виртуальной среде. Обычно он намного медленнее, чем хост-GPU, что означает, что ожидаемый уровень производительности на выделенном GPU будет примерно эквивалентен `DEVICE_TYPE_INTEGRATED_GPU`. Сквозной GPU виртуальной машины (например, VFIO) не будет сообщать тип устройства как `DEVICE_TYPE_VIRTUAL_GPU`. Вместо этого тип устройства хост-GPU будет сообщаться так, как если бы GPU не был эмулирован.

<a id="entry-80fad18fde7ad0"></a>

### `DEVICE_TYPE_CPU`

Значение `4` · Перечисление `DeviceType`

Устройство рендеринга обеспечивается программной эмуляцией (например, Lavapipe или [SwiftShader](https://github.com/google/swiftshader)). Это самый медленный тип доступного устройства рендеринга; обычно он намного медленнее, чем `DEVICE_TYPE_INTEGRATED_GPU`.

<a id="entry-16ac05a1b47d42"></a>

### `DEVICE_TYPE_MAX`

Значение `5` · Перечисление `DeviceType`

Представляет размер перечисления `DeviceType`.

<a id="entry-f9c444ad69776e"></a>

### `DRIVER_RESOURCE_LOGICAL_DEVICE`

Значение `0` · Перечисление `DriverResource`

Объект конкретного устройства, основанный на физическом устройстве (параметр `rid` игнорируется).
- Vulkan: Ресурс драйвера устройства Vulkan (`VkDevice`).
- D3D12: Ресурс драйвера устройства D3D12 (`ID3D12Device`).
- Metal: Ресурс драйвера устройства Metal (`MTLDevice`).

<a id="entry-0fde8ecb8f5e45"></a>

### `DRIVER_RESOURCE_PHYSICAL_DEVICE`

Значение `1` · Перечисление `DriverResource`

Физическое устройство, на котором основано конкретное логическое устройство (параметр `rid` игнорируется).
- Vulkan: `VkPhysicalDevice`.
- D3D12: `IDXGIAdapter`.

<a id="entry-bbb40f3807acdd"></a>

### `DRIVER_RESOURCE_TOPMOST_OBJECT`

Значение `2` · Перечисление `DriverResource`

Самый верхний объект записи графического API (параметр `rid` игнорируется).
- Vulkan: `VkInstance`.

<a id="entry-6a5cafe98e4594"></a>

### `DRIVER_RESOURCE_COMMAND_QUEUE`

Значение `3` · Перечисление `DriverResource`

Основная очередь команд для графических вычислений (параметр `rid` игнорируется).
- Vulkan: `VkQueue`.
- D3D12: `ID3D12CommandQueue`.
- Metal: `MTLCommandQueue`.

<a id="entry-1ebe085fcd2685"></a>

### `DRIVER_RESOURCE_QUEUE_FAMILY`

Значение `4` · Перечисление `DriverResource`

Конкретное семейство, к которому принадлежит основная очередь (параметр `rid` игнорируется).
- Vulkan: Индекс семейства очереди, `uint32_t`.

<a id="entry-bff7d3dc7e155f"></a>

### `DRIVER_RESOURCE_TEXTURE`

Значение `5` · Перечисление `DriverResource`

- Vulkan: `VkImage`.
- D3D12: `ID3D12Resource`.

<a id="entry-8e0d934c861a87"></a>

### `DRIVER_RESOURCE_TEXTURE_VIEW`

Значение `6` · Перечисление `DriverResource`

Вид собственной или общей текстуры.
- Vulkan: `VkImageView`.
- D3D12: `ID3D12Resource`.

<a id="entry-20748b129e9344"></a>

### `DRIVER_RESOURCE_TEXTURE_DATA_FORMAT`

Значение `7` · Перечисление `DriverResource`

Собственный идентификатор формата данных текстуры.
- Vulkan: `VkFormat`.
- D3D12: `DXGI_FORMAT`.

<a id="entry-15b38049adbed8"></a>

### `DRIVER_RESOURCE_SAMPLER`

Значение `8` · Перечисление `DriverResource`

- Вулкан: `VkSampler`.

<a id="entry-c35f31b33ca009"></a>

### `DRIVER_RESOURCE_UNIFORM_SET`

Значение `9` · Перечисление `DriverResource`

- Вулкан: `VkDescriptorSet`.

<a id="entry-cb50070f49a2cc"></a>

### `DRIVER_RESOURCE_BUFFER`

Значение `10` · Перечисление `DriverResource`

Буфер любого типа (хранилище, вершинный и т. д.).
- Vulkan: `VkBuffer`.
- D3D12: `ID3D12Resource`.

<a id="entry-21204f0c6771b4"></a>

### `DRIVER_RESOURCE_COMPUTE_PIPELINE`

Значение `11` · Перечисление `DriverResource`

- Vulkan: `VkPipeline`.
- Metal: `MTLComputePipelineState`.

<a id="entry-101a50ead193b4"></a>

### `DRIVER_RESOURCE_RENDER_PIPELINE`

Значение `12` · Перечисление `DriverResource`

- Vulkan: `VkPipeline`.
- Metal: `MTLRenderPipelineState`.

<a id="entry-8f6f83d8b9cf21"></a>

### `DRIVER_RESOURCE_VULKAN_DEVICE`

Значение `0` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_LOGICAL_DEVICE`.

<a id="entry-8c41bf58e26d18"></a>

### `DRIVER_RESOURCE_VULKAN_PHYSICAL_DEVICE`

Значение `1` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_PHYSICAL_DEVICE`.

<a id="entry-f615750c36f0a6"></a>

### `DRIVER_RESOURCE_VULKAN_INSTANCE`

Значение `2` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_TOPMOST_OBJECT`.

<a id="entry-fef8c06c4e65fe"></a>

### `DRIVER_RESOURCE_VULKAN_QUEUE`

Значение `3` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_COMMAND_QUEUE`.

<a id="entry-74203733c4f83a"></a>

### `DRIVER_RESOURCE_VULKAN_QUEUE_FAMILY_INDEX`

Значение `4` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_QUEUE_FAMILY`.

<a id="entry-8c14d764b3d38c"></a>

### `DRIVER_RESOURCE_VULKAN_IMAGE`

Значение `5` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_TEXTURE`.

<a id="entry-b0e838ce02995f"></a>

### `DRIVER_RESOURCE_VULKAN_IMAGE_VIEW`

Значение `6` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_TEXTURE_VIEW`.

<a id="entry-4639f073dce066"></a>

### `DRIVER_RESOURCE_VULKAN_IMAGE_NATIVE_TEXTURE_FORMAT`

Значение `7` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_TEXTURE_DATA_FORMAT`.

<a id="entry-23a01d9e956fb0"></a>

### `DRIVER_RESOURCE_VULKAN_SAMPLER`

Значение `8` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_SAMPLER`.

<a id="entry-9727da2302f773"></a>

### `DRIVER_RESOURCE_VULKAN_DESCRIPTOR_SET`

Значение `9` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_UNIFORM_SET`.

<a id="entry-a1b507fbb96f62"></a>

### `DRIVER_RESOURCE_VULKAN_BUFFER`

Значение `10` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_BUFFER`.

<a id="entry-14217fd8db8e48"></a>

### `DRIVER_RESOURCE_VULKAN_COMPUTE_PIPELINE`

Значение `11` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_COMPUTE_PIPELINE`.

<a id="entry-2a952102b6215a"></a>

### `DRIVER_RESOURCE_VULKAN_RENDER_PIPELINE`

Значение `12` · Перечисление `DriverResource`

**deprecated** Вместо этого используйте `DRIVER_RESOURCE_RENDER_PIPELINE`.

<a id="entry-ecada27366d2da"></a>

### `DATA_FORMAT_R4G4_UNORM_PACK8`

Значение `0` · Перечисление `DataFormat`

Формат данных красного/зеленого каналов 4 бита на канал, упакованный в 8 бит. Значения находятся в диапазоне `[0.0, 1.0]`.
**Примечание:** Более подробную информацию обо всех форматах данных можно найти в разделе [Идентификация форматов](https://registry.khronos.org/vulkan/specs/1.1/html/vkspec.html#_identification_of_formats) спецификации Vulkan, а также в перечислении [VkFormat](https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkFormat.html).

<a id="entry-1e4962defd3f2e"></a>

### `DATA_FORMAT_R4G4B4A4_UNORM_PACK16`

Значение `1` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа по 4 бита на канал, упакованный в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-ff3cfcead69118"></a>

### `DATA_FORMAT_B4G4R4A4_UNORM_PACK16`

Значение `2` · Перечисление `DataFormat`

Формат данных 4-битного канала синего/зеленого/красного/альфа-канала, упакованный в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-c884cc14dfd31c"></a>

### `DATA_FORMAT_R5G6B5_UNORM_PACK16`

Значение `3` · Перечисление `DataFormat`

Формат данных канала красный/зеленый/синий с 5 битами красного, 6 битами зеленого и 5 битами синего, упакованными в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-43db71dd1a7cc2"></a>

### `DATA_FORMAT_B5G6R5_UNORM_PACK16`

Значение `4` · Перечисление `DataFormat`

Формат данных канала синий/зеленый/красный с 5 битами синего, 6 битами зеленого и 5 битами красного, упакованными в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-7ff18df108f384"></a>

### `DATA_FORMAT_R5G5B5A1_UNORM_PACK16`

Значение `5` · Перечисление `DataFormat`

Формат данных канала красный/зеленый/синий/альфа с 5 битами красного, 6 битами зеленого, 5 битами синего и 1 битом альфа, упакованными в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-a4554a206cc11f"></a>

### `DATA_FORMAT_B5G5R5A1_UNORM_PACK16`

Значение `6` · Перечисление `DataFormat`

Формат данных канала синий/зеленый/красный/альфа с 5 битами синего, 6 битами зеленого, 5 битами красного и 1 битом альфа, упакованными в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-71a842802acc63"></a>

### `DATA_FORMAT_A1R5G5B5_UNORM_PACK16`

Значение `7` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий с 1 битом альфа, 5 битами красного, 6 битами зеленого и 5 битами синего, упакованными в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-af0fcebe52896f"></a>

### `DATA_FORMAT_R8_UNORM`

Значение `8` · Перечисление `DataFormat`

Формат данных красного канала без знака с плавающей точкой, 8 бит на канал, с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-cae4d908e6fa57"></a>

### `DATA_FORMAT_R8_SNORM`

Значение `9` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и знаком 8 бит на канал с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-8164e550acd855"></a>

### `DATA_FORMAT_R8_USCALED`

Значение `10` · Перечисление `DataFormat`

Формат данных красного канала без знака с плавающей точкой, 8 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-495194a74e1043"></a>

### `DATA_FORMAT_R8_SSCALED`

Значение `11` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и знаком 8 бит на канал с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-c806defc8e87db"></a>

### `DATA_FORMAT_R8_UINT`

Значение `12` · Перечисление `DataFormat`

Формат данных красного канала без знака 8-бит на канал. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-a2640a40282a08"></a>

### `DATA_FORMAT_R8_SINT`

Значение `13` · Перечисление `DataFormat`

Формат данных красного канала со знаком 8 бит на канал. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-6543af1705ccbc"></a>

### `DATA_FORMAT_R8_SRGB`

Значение `14` · Перечисление `DataFormat`

8-битный формат данных красного канала с плавающей запятой без знака на канал, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-62b693fcb98a90"></a>

### `DATA_FORMAT_R8G8_UNORM`

Значение `15` · Перечисление `DataFormat`

Формат данных красного/зеленого канала без знака с плавающей точкой, 8 бит на канал, с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-43b0d41384d0fe"></a>

### `DATA_FORMAT_R8G8_SNORM`

Значение `16` · Перечисление `DataFormat`

Формат данных красного/зеленого канала с плавающей точкой и знаком 8 бит на канал с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-7ba285c3d20a85"></a>

### `DATA_FORMAT_R8G8_USCALED`

Значение `17` · Перечисление `DataFormat`

Формат данных красного/зеленого канала без знака с плавающей точкой, 8 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-04d1eeb4120b83"></a>

### `DATA_FORMAT_R8G8_SSCALED`

Значение `18` · Перечисление `DataFormat`

Формат данных красного/зеленого канала с плавающей точкой, 8 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-ab3164bb0840cd"></a>

### `DATA_FORMAT_R8G8_UINT`

Значение `19` · Перечисление `DataFormat`

Формат данных красного/зеленого канала без знака 8-бит на канал. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-c2fa5322b1901b"></a>

### `DATA_FORMAT_R8G8_SINT`

Значение `20` · Перечисление `DataFormat`

Формат данных красного/зеленого канала со знаком 8 бит на канал. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-e0825fa2815f9e"></a>

### `DATA_FORMAT_R8G8_SRGB`

Значение `21` · Перечисление `DataFormat`

8-битный формат данных красного/зеленого канала с плавающей запятой без знака на канал, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-eb7949b85c9751"></a>

### `DATA_FORMAT_R8G8B8_UNORM`

Значение `22` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой и беззнаковым 8-битным каналом с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-4ff948353b50e3"></a>

### `DATA_FORMAT_R8G8B8_SNORM`

Значение `23` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой и 8 битами на канал с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-fac10624d9bf75"></a>

### `DATA_FORMAT_R8G8B8_USCALED`

Значение `24` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой и беззнаковым 8-битным каналом с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-99fbb5c59458e5"></a>

### `DATA_FORMAT_R8G8B8_SSCALED`

Значение `25` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой, 8 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-75b9771ecf382a"></a>

### `DATA_FORMAT_R8G8B8_UINT`

Значение `26` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета без знака 8 бит на канал. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-4131f77b17b601"></a>

### `DATA_FORMAT_R8G8B8_SINT`

Значение `27` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета со знаком 8 бит на канал. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-affc21f29df5f9"></a>

### `DATA_FORMAT_R8G8B8_SRGB`

Значение `28` · Перечисление `DataFormat`

8-битный формат данных каналов красного/зеленого/синего цвета с плавающей запятой без знака на канал, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-dbc7d16b8bf4d2"></a>

### `DATA_FORMAT_B8G8R8_UNORM`

Значение `29` · Перечисление `DataFormat`

Формат данных синего/зеленого/красного канала с плавающей точкой и беззнаковым 8-битным каналом с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-d7321b75b79013"></a>

### `DATA_FORMAT_B8G8R8_SNORM`

Значение `30` · Перечисление `DataFormat`

Формат данных синего/зеленого/красного канала с плавающей точкой, 8 бит на канал, со знаком, с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-e87e9b0ff38b97"></a>

### `DATA_FORMAT_B8G8R8_USCALED`

Значение `31` · Перечисление `DataFormat`

Формат данных синего/зеленого/красного каналов с плавающей точкой и беззнаковым разрешением 8 бит на канал с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-43d10c87ff429a"></a>

### `DATA_FORMAT_B8G8R8_SSCALED`

Значение `32` · Перечисление `DataFormat`

Формат данных синего/зеленого/красного канала с плавающей точкой, 8 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-00771d691d4c14"></a>

### `DATA_FORMAT_B8G8R8_UINT`

Значение `33` · Перечисление `DataFormat`

Формат данных 8-битного на канал беззнакового целого числа синего/зеленого/красного канала. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-167c0cb46ed5f5"></a>

### `DATA_FORMAT_B8G8R8_SINT`

Значение `34` · Перечисление `DataFormat`

Формат данных 8-битного на канал знакового целого числа синего/зеленого/красного канала. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-0dcc70c91282c3"></a>

### `DATA_FORMAT_B8G8R8_SRGB`

Значение `35` · Перечисление `DataFormat`

8-битный формат данных синего/зеленого/красного цвета с плавающей запятой без знака на канал, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-6491df78a8e4b4"></a>

### `DATA_FORMAT_R8G8B8A8_UNORM`

Значение `36` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с 8 битами на канал без знака и плавающей точкой с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-ca112ce70a5bee"></a>

### `DATA_FORMAT_R8G8B8A8_SNORM`

Значение `37` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа со знаком 8 бит на канал и плавающей точкой с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-a8f101356ecb8a"></a>

### `DATA_FORMAT_R8G8B8A8_USCALED`

Значение `38` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с плавающей точкой, без знака, 8 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-44f3ff308bea86"></a>

### `DATA_FORMAT_R8G8B8A8_SSCALED`

Значение `39` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с плавающей точкой, 8 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-4bdce834fca86d"></a>

### `DATA_FORMAT_R8G8B8A8_UINT`

Значение `40` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с 8-битным беззнаковым целым числом. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-a2337d5cdc9f11"></a>

### `DATA_FORMAT_R8G8B8A8_SINT`

Значение `41` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа со знаком 8 бит на канал. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-dfad6464336e83"></a>

### `DATA_FORMAT_R8G8B8A8_SRGB`

Значение `42` · Перечисление `DataFormat`

8-битный формат данных с плавающей запятой без знака для каждого канала: красный/зеленый/синий/альфа-канал, нормализованное значение и нелинейное кодирование sRGB. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-da50ec6d285440"></a>

### `DATA_FORMAT_B8G8R8A8_UNORM`

Значение `43` · Перечисление `DataFormat`

Формат данных 8-битного канала без знака с плавающей точкой синего/зеленого/красного/альфа с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-caca12eebc198f"></a>

### `DATA_FORMAT_B8G8R8A8_SNORM`

Значение `44` · Перечисление `DataFormat`

Формат данных канала синего/зеленого/красного/альфа со знаком 8 бит на канал и плавающей точкой с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-a8bc5d45002745"></a>

### `DATA_FORMAT_B8G8R8A8_USCALED`

Значение `45` · Перечисление `DataFormat`

Формат данных канала синего/зеленого/красного/альфа с плавающей точкой, без знака, 8 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-b00685aab9b639"></a>

### `DATA_FORMAT_B8G8R8A8_SSCALED`

Значение `46` · Перечисление `DataFormat`

Формат данных канала синего/зеленого/красного/альфа с плавающей точкой, 8 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-7f109f0c413eb7"></a>

### `DATA_FORMAT_B8G8R8A8_UINT`

Значение `47` · Перечисление `DataFormat`

Формат данных 8-битного на канал беззнакового целого числа синего/зеленого/красного/альфа-канала. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-7dacd5bf806cf8"></a>

### `DATA_FORMAT_B8G8R8A8_SINT`

Значение `48` · Перечисление `DataFormat`

Формат данных 8-битного на канал знакового целого числа синего/зеленого/красного/альфа-канала. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-30f7d7897058d5"></a>

### `DATA_FORMAT_B8G8R8A8_SRGB`

Значение `49` · Перечисление `DataFormat`

8-битный формат данных с плавающей запятой без знака для каждого канала: синий/зеленый/красный/альфа-канал, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-15a39d377ee5c6"></a>

### `DATA_FORMAT_A8B8G8R8_UNORM_PACK32`

Значение `50` · Перечисление `DataFormat`

Формат данных альфа/красного/зеленого/синего каналов с плавающей точкой и беззнаковым 8-битным каналом с нормализованным значением, упакованным в 32 бита. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-fc7dc27188b0de"></a>

### `DATA_FORMAT_A8B8G8R8_SNORM_PACK32`

Значение `51` · Перечисление `DataFormat`

Формат данных альфа/красного/зеленого/синего каналов с плавающей точкой и 8 битами на канал с нормализованным значением, упакованным в 32 бита. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-ace336b3bf31a2"></a>

### `DATA_FORMAT_A8B8G8R8_USCALED_PACK32`

Значение `52` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий с плавающей точкой, без знака, 8 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой), упакованный в 32 бита. Значения находятся в диапазоне `[0.0, 255.0]`.

<a id="entry-7e408c7cffffb5"></a>

### `DATA_FORMAT_A8B8G8R8_SSCALED_PACK32`

Значение `53` · Перечисление `DataFormat`

Формат данных альфа/красного/зеленого/синего каналов с плавающей точкой, 8 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой), упакованное в 32 бита. Значения находятся в диапазоне `[-127.0, 127.0]`.

<a id="entry-cfdec69aeea705"></a>

### `DATA_FORMAT_A8B8G8R8_UINT_PACK32`

Значение `54` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий без знака, 8 бит на канал, упакованный в 32 бита. Значения находятся в диапазоне `[0, 255]`.

<a id="entry-00e0fa6b986bbd"></a>

### `DATA_FORMAT_A8B8G8R8_SINT_PACK32`

Значение `55` · Перечисление `DataFormat`

Формат данных 8-битного на канал знакового целого числа альфа/красного/зеленого/синего каналов, упакованный в 32 бита. Значения находятся в диапазоне `[-127, 127]`.

<a id="entry-75f34305cd2186"></a>

### `DATA_FORMAT_A8B8G8R8_SRGB_PACK32`

Значение `56` · Перечисление `DataFormat`

8-битный формат данных для каждого канала в формате беззнаковых чисел с плавающей запятой (альфа/красный/зеленый/синий), с нормализованным значением и нелинейным кодированием sRGB, упакованный в 32 бита. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-d0d827e12111b8"></a>

### `DATA_FORMAT_A2R10G10B10_UNORM_PACK32`

Значение `57` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий без знака с плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит красного, 10 бит зеленого и 10 бит синего. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-28866aba660ea5"></a>

### `DATA_FORMAT_A2R10G10B10_SNORM_PACK32`

Значение `58` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий со знаком и плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит красного, 10 бит зеленого и 10 бит синего. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-34ea2dee7ab818"></a>

### `DATA_FORMAT_A2R10G10B10_USCALED_PACK32`

Значение `59` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий без знака с плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит красного, 10 бит зеленого и 10 бит синего. Значения находятся в диапазоне `[0.0, 1023.0]` для красного/зеленого/синего и `[0.0, 3.0]` для альфа.

<a id="entry-fb08555c3d7c03"></a>

### `DATA_FORMAT_A2R10G10B10_SSCALED_PACK32`

Значение `60` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий со знаком и плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит красного, 10 бит зеленого и 10 бит синего. Значения находятся в диапазоне `[-511.0, 511.0]` для красного/зеленого/синего и `[-1.0, 1.0]` для альфа.

<a id="entry-93a4a293c15057"></a>

### `DATA_FORMAT_A2R10G10B10_UINT_PACK32`

Значение `61` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий без знака с нормализованным значением, упакованный в 32 бита. Формат содержит 2 бита альфа, 10 бит красного, 10 бит зеленого и 10 бит синего. Значения находятся в диапазоне `[0, 1023]` для красного/зеленого/синего и `[0, 3]` для альфа.

<a id="entry-6bd8187dd078a5"></a>

### `DATA_FORMAT_A2R10G10B10_SINT_PACK32`

Значение `62` · Перечисление `DataFormat`

Формат данных канала альфа/красный/зеленый/синий со знаком в виде целого числа с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит красного, 10 бит зеленого и 10 бит синего. Значения находятся в диапазоне `[-511, 511]` для красного/зеленого/синего и `[-1, 1]` для альфа.

<a id="entry-41c3996b1075ba"></a>

### `DATA_FORMAT_A2B10G10R10_UNORM_PACK32`

Значение `63` · Перечисление `DataFormat`

Формат данных канала альфа/синий/зеленый/красный без знака с плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит синего, 10 бит зеленого и 10 бит красного. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-a289d5460fef00"></a>

### `DATA_FORMAT_A2B10G10R10_SNORM_PACK32`

Значение `64` · Перечисление `DataFormat`

Формат данных альфа/синего/зеленого/красного канала со знаком и плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит синего, 10 бит зеленого и 10 бит красного. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-fa53d52d06e678"></a>

### `DATA_FORMAT_A2B10G10R10_USCALED_PACK32`

Значение `65` · Перечисление `DataFormat`

Формат данных канала альфа/синий/зеленый/красный без знака с плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит синего, 10 бит зеленого и 10 бит красного. Значения находятся в диапазоне `[0.0, 1023.0]` для синего/зеленого/красного и `[0.0, 3.0]` для альфа.

<a id="entry-52193aca9b7d14"></a>

### `DATA_FORMAT_A2B10G10R10_SSCALED_PACK32`

Значение `66` · Перечисление `DataFormat`

Формат данных канала альфа/синий/зеленый/красный со знаком и плавающей точкой с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит синего, 10 бит зеленого и 10 бит красного. Значения находятся в диапазоне `[-511.0, 511.0]` для синего/зеленого/красного и `[-1.0, 1.0]` для альфа.

<a id="entry-7fdb76b634cf77"></a>

### `DATA_FORMAT_A2B10G10R10_UINT_PACK32`

Значение `67` · Перечисление `DataFormat`

Формат данных канала альфа/синий/зеленый/красный без знака с нормализованным значением, упакованный в 32 бита. Формат содержит 2 бита альфа, 10 бит синего, 10 бит зеленого и 10 бит красного. Значения находятся в диапазоне `[0, 1023]` для синего/зеленого/красного и `[0, 3]` для альфа.

<a id="entry-8a8eaa0fafb1d4"></a>

### `DATA_FORMAT_A2B10G10R10_SINT_PACK32`

Значение `68` · Перечисление `DataFormat`

Формат данных канала альфа/синий/зеленый/красный со знаком в виде целого числа с нормализованным значением, упакованным в 32 бита. Формат содержит 2 бита альфа, 10 бит синего, 10 бит зеленого и 10 бит красного. Значения находятся в диапазоне `[-511, 511]` для синего/зеленого/красного и `[-1, 1]` для альфа.

<a id="entry-f61359eb59465c"></a>

### `DATA_FORMAT_R16_UNORM`

Значение `69` · Перечисление `DataFormat`

16-битный на канал беззнаковый формат данных с плавающей точкой красного канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-51874826e00287"></a>

### `DATA_FORMAT_R16_SNORM`

Значение `70` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и 16 битами на канал со знаком и нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-f33b8046cad357"></a>

### `DATA_FORMAT_R16_USCALED`

Значение `71` · Перечисление `DataFormat`

Формат данных красного канала без знака с плавающей точкой, 16 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 65535.0]`.

<a id="entry-738d31943b6d5f"></a>

### `DATA_FORMAT_R16_SSCALED`

Значение `72` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и знаком 16 бит на канал с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-32767.0, 32767.0]`.

<a id="entry-bb0ffdbd8bdda8"></a>

### `DATA_FORMAT_R16_UINT`

Значение `73` · Перечисление `DataFormat`

Формат данных красного канала без знака 16 бит на канал. Значения находятся в диапазоне `[0.0, 65535]`.

<a id="entry-20114d58029558"></a>

### `DATA_FORMAT_R16_SINT`

Значение `74` · Перечисление `DataFormat`

Формат данных красного канала со знаком 16 бит на канал. Значения находятся в диапазоне `[-32767, 32767]`.

<a id="entry-0ab94b04b6075b"></a>

### `DATA_FORMAT_R16_SFLOAT`

Значение `75` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и знаком, 16 бит на канал, значение сохраняется «как есть».

<a id="entry-255e87512ce171"></a>

### `DATA_FORMAT_R16G16_UNORM`

Значение `76` · Перечисление `DataFormat`

16-битный на канал беззнаковый формат данных с плавающей точкой красного/зеленого канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-25709dc46c0858"></a>

### `DATA_FORMAT_R16G16_SNORM`

Значение `77` · Перечисление `DataFormat`

Формат данных красного/зеленого канала с плавающей точкой и 16 битами на канал, со знаком, с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-3c8702eae5741c"></a>

### `DATA_FORMAT_R16G16_USCALED`

Значение `78` · Перечисление `DataFormat`

Формат данных красного/зеленого канала без знака с плавающей точкой, 16 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 65535.0]`.

<a id="entry-f414d7dc7fa256"></a>

### `DATA_FORMAT_R16G16_SSCALED`

Значение `79` · Перечисление `DataFormat`

Формат данных красного/зеленого канала с плавающей точкой, 16 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-32767.0, 32767.0]`.

<a id="entry-39307b6a1eef43"></a>

### `DATA_FORMAT_R16G16_UINT`

Значение `80` · Перечисление `DataFormat`

Формат данных красного/зеленого канала без знака 16 бит на канал. Значения находятся в диапазоне `[0.0, 65535]`.

<a id="entry-4930e7295d71a4"></a>

### `DATA_FORMAT_R16G16_SINT`

Значение `81` · Перечисление `DataFormat`

Формат данных красного/зеленого канала со знаком 16 бит на канал. Значения находятся в диапазоне `[-32767, 32767]`.

<a id="entry-95f1b19f9bcbed"></a>

### `DATA_FORMAT_R16G16_SFLOAT`

Значение `82` · Перечисление `DataFormat`

Формат данных красного/зеленого каналов с плавающей точкой и 16-битным знаком на канал, значение сохраняется «как есть».

<a id="entry-beba697e610abd"></a>

### `DATA_FORMAT_R16G16B16_UNORM`

Значение `83` · Перечисление `DataFormat`

16-битный на канал беззнаковый формат данных с плавающей точкой красного/зеленого/синего канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-1a8ec05e4d93cd"></a>

### `DATA_FORMAT_R16G16B16_SNORM`

Значение `84` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой и 16 битами на канал, со знаком, с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-08be2bec68a434"></a>

### `DATA_FORMAT_R16G16B16_USCALED`

Значение `85` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой и беззнаковым 16-битным каналом с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 65535.0]`.

<a id="entry-a45eda2876b729"></a>

### `DATA_FORMAT_R16G16B16_SSCALED`

Значение `86` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета с плавающей точкой, 16 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-32767.0, 32767.0]`.

<a id="entry-9eb329fd504312"></a>

### `DATA_FORMAT_R16G16B16_UINT`

Значение `87` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета без знака, 16 бит на канал. Значения находятся в диапазоне `[0.0, 65535]`.

<a id="entry-827e1d41fde037"></a>

### `DATA_FORMAT_R16G16B16_SINT`

Значение `88` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета со знаком 16 бит на канал. Значения находятся в диапазоне `[-32767, 32767]`.

<a id="entry-cb2c399c2231a9"></a>

### `DATA_FORMAT_R16G16B16_SFLOAT`

Значение `89` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего каналов с плавающей точкой и 16 битами на канал, со значением, сохраняемым «как есть».

<a id="entry-37b5fdf622fdd5"></a>

### `DATA_FORMAT_R16G16B16A16_UNORM`

Значение `90` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с 16 битами на канал без знака и плавающей точкой с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-7d60552d218e16"></a>

### `DATA_FORMAT_R16G16B16A16_SNORM`

Значение `91` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа со знаком и плавающей точкой, 16 бит на канал, с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`.

<a id="entry-e0c0f80959a164"></a>

### `DATA_FORMAT_R16G16B16A16_USCALED`

Значение `92` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с плавающей точкой, без знака, 16 бит на канал, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[0.0, 65535.0]`.

<a id="entry-8ac8ceb5dbdafb"></a>

### `DATA_FORMAT_R16G16B16A16_SSCALED`

Значение `93` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с плавающей точкой, 16 бит на канал, со знаком, с масштабированным значением (значение преобразуется из целого числа в число с плавающей точкой). Значения находятся в диапазоне `[-32767.0, 32767.0]`.

<a id="entry-a5aa8cacb5191f"></a>

### `DATA_FORMAT_R16G16B16A16_UINT`

Значение `94` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с 16-битным беззнаковым целым числом. Значения находятся в диапазоне `[0.0, 65535]`.

<a id="entry-614c62477c9dd2"></a>

### `DATA_FORMAT_R16G16B16A16_SINT`

Значение `95` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа со знаком 16 бит на канал. Значения находятся в диапазоне `[-32767, 32767]`.

<a id="entry-6f243dfabaf44a"></a>

### `DATA_FORMAT_R16G16B16A16_SFLOAT`

Значение `96` · Перечисление `DataFormat`

Формат данных красного, зеленого, синего и альфа-канала с плавающей точкой и 16-битным знаком, значение сохраняется «как есть».

<a id="entry-236031e700fbc3"></a>

### `DATA_FORMAT_R32_UINT`

Значение `97` · Перечисление `DataFormat`

Формат данных красного канала без знака, 32 бита на канал. Значения находятся в диапазоне `[0, 2^32 - 1]`.

<a id="entry-8fcf406e81f347"></a>

### `DATA_FORMAT_R32_SINT`

Значение `98` · Перечисление `DataFormat`

Формат данных красного канала со знаком 32 бита на канал. Значения находятся в диапазоне `[2^31 + 1, 2^31 - 1]`.

<a id="entry-29dd2474db7905"></a>

### `DATA_FORMAT_R32_SFLOAT`

Значение `99` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и 32-битным знаком на канал, значение сохраняется «как есть».

<a id="entry-4074ed3a1b11fa"></a>

### `DATA_FORMAT_R32G32_UINT`

Значение `100` · Перечисление `DataFormat`

Формат данных канала красного/зеленого цвета без знака, 32 бита на канал. Значения находятся в диапазоне `[0, 2^32 - 1]`.

<a id="entry-29c0148055c856"></a>

### `DATA_FORMAT_R32G32_SINT`

Значение `101` · Перечисление `DataFormat`

Формат данных красного/зеленого канала со знаком 32 бита на канал. Значения находятся в диапазоне `[2^31 + 1, 2^31 - 1]`.

<a id="entry-254c87440cb0f2"></a>

### `DATA_FORMAT_R32G32_SFLOAT`

Значение `102` · Перечисление `DataFormat`

Формат данных красного/зеленого каналов с плавающей точкой и 32-битным знаком на канал, значение сохраняется «как есть».

<a id="entry-882c979e176095"></a>

### `DATA_FORMAT_R32G32B32_UINT`

Значение `103` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета без знака, 32 бита на канал. Значения находятся в диапазоне `[0, 2^32 - 1]`.

<a id="entry-3df683014622e8"></a>

### `DATA_FORMAT_R32G32B32_SINT`

Значение `104` · Перечисление `DataFormat`

Формат данных 32-битного на канал знакового целого числа красного/зеленого/синего канала. Значения находятся в диапазоне `[2^31 + 1, 2^31 - 1]`.

<a id="entry-fbd64374fb8686"></a>

### `DATA_FORMAT_R32G32B32_SFLOAT`

Значение `105` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего каналов с плавающей точкой и 32-битным знаком, значение сохраняется «как есть».

<a id="entry-f8887576bca339"></a>

### `DATA_FORMAT_R32G32B32A32_UINT`

Значение `106` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с 32-битным беззнаковым целым числом. Значения находятся в диапазоне `[0, 2^32 - 1]`.

<a id="entry-b1bd49880a2f66"></a>

### `DATA_FORMAT_R32G32B32A32_SINT`

Значение `107` · Перечисление `DataFormat`

Формат данных 32-битного на канал знакового целого числа красного/зеленого/синего/альфа-канала. Значения находятся в диапазоне `[2^31 + 1, 2^31 - 1]`.

<a id="entry-dc79edb1480a84"></a>

### `DATA_FORMAT_R32G32B32A32_SFLOAT`

Значение `108` · Перечисление `DataFormat`

Формат данных красного, зеленого, синего и альфа-канала с плавающей точкой и 32-битным знаком, значение сохраняется «как есть».

<a id="entry-52bfc3fa6f5126"></a>

### `DATA_FORMAT_R64_UINT`

Значение `109` · Перечисление `DataFormat`

Формат данных красного канала без знака 64-бит на канал. Значения находятся в диапазоне `[0, 2^64 - 1]`.

<a id="entry-c297e8b979d07c"></a>

### `DATA_FORMAT_R64_SINT`

Значение `110` · Перечисление `DataFormat`

Формат данных красного канала со знаком 64 бита на канал. Значения находятся в диапазоне `[2^63 + 1, 2^63 - 1]`.

<a id="entry-5a2d0ea6cba171"></a>

### `DATA_FORMAT_R64_SFLOAT`

Значение `111` · Перечисление `DataFormat`

Формат данных красного канала с плавающей точкой и знаком, 64 бита на канал, значение сохраняется «как есть».

<a id="entry-0feb74ecf838a4"></a>

### `DATA_FORMAT_R64G64_UINT`

Значение `112` · Перечисление `DataFormat`

Формат данных 64-битного на канал беззнакового целого числа красного/зеленого канала. Значения находятся в диапазоне `[0, 2^64 - 1]`.

<a id="entry-9f444fe7045df5"></a>

### `DATA_FORMAT_R64G64_SINT`

Значение `113` · Перечисление `DataFormat`

Формат данных красного/зеленого канала со знаком 64 бита на канал. Значения находятся в диапазоне `[2^63 + 1, 2^63 - 1]`.

<a id="entry-1ad55d20c820f4"></a>

### `DATA_FORMAT_R64G64_SFLOAT`

Значение `114` · Перечисление `DataFormat`

Формат данных красного/зеленого каналов с плавающей точкой и 64-битным знаком, значение сохраняется «как есть».

<a id="entry-14fa15caacfd05"></a>

### `DATA_FORMAT_R64G64B64_UINT`

Значение `115` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего цвета без знака 64 бита на канал. Значения находятся в диапазоне `[0, 2^64 - 1]`.

<a id="entry-5b5402058132d1"></a>

### `DATA_FORMAT_R64G64B64_SINT`

Значение `116` · Перечисление `DataFormat`

Формат данных 64-битного на канал знакового целого числа красного/зеленого/синего канала. Значения находятся в диапазоне `[2^63 + 1, 2^63 - 1]`.

<a id="entry-e610b709b6cd65"></a>

### `DATA_FORMAT_R64G64B64_SFLOAT`

Значение `117` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего каналов с плавающей точкой и 64-битным знаком, значение сохраняется «как есть».

<a id="entry-28a693a945c08d"></a>

### `DATA_FORMAT_R64G64B64A64_UINT`

Значение `118` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего/альфа с 64-битным беззнаковым целым числом. Значения находятся в диапазоне `[0, 2^64 - 1]`.

<a id="entry-ed9545c166efa4"></a>

### `DATA_FORMAT_R64G64B64A64_SINT`

Значение `119` · Перечисление `DataFormat`

Формат данных 64-битного на канал знакового целого числа красного/зеленого/синего/альфа-канала. Значения находятся в диапазоне `[2^63 + 1, 2^63 - 1]`.

<a id="entry-4b46e6b100b71a"></a>

### `DATA_FORMAT_R64G64B64A64_SFLOAT`

Значение `120` · Перечисление `DataFormat`

Формат данных красного, зеленого, синего и альфа-каналов с плавающей точкой и 64-битным знаком, значение сохраняется «как есть».

<a id="entry-5ff8fbcf8365b0"></a>

### `DATA_FORMAT_B10G11R11_UFLOAT_PACK32`

Значение `121` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой blue/green/red, значение которого хранится как есть, упаковано в 32 бита. Точность формата составляет 10 бит синего канала, 11 бит зеленого канала и 11 бит красного канала.

<a id="entry-9fdae1a85b27e0"></a>

### `DATA_FORMAT_E5B9G9R9_UFLOAT_PACK32`

Значение `122` · Перечисление `DataFormat`

Формат данных экспозиции/синего/зеленого/красного без знака с плавающей точкой, значение хранится как есть, упаковано в 32 бита. Точность формата составляет 5 бит экспозиции, 9 бит синего канала, 9 бит зеленого канала и 9 бит красного канала.

<a id="entry-3d05f8736778b5"></a>

### `DATA_FORMAT_D16_UNORM`

Значение `123` · Перечисление `DataFormat`

16-битный беззнаковый формат данных с плавающей точкой глубины с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-d0b1da7ab9e149"></a>

### `DATA_FORMAT_X8_D24_UNORM_PACK32`

Значение `124` · Перечисление `DataFormat`

24-битный беззнаковый формат данных глубины с плавающей точкой с нормализованным значением, плюс 8 неиспользуемых бит, упакованных в 32 бита. Значения глубины находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-0be17a93897045"></a>

### `DATA_FORMAT_D32_SFLOAT`

Значение `125` · Перечисление `DataFormat`

32-битный знаковый формат данных глубины с плавающей точкой, значение которого сохраняется «как есть».

<a id="entry-ba69667a7178dc"></a>

### `DATA_FORMAT_S8_UINT`

Значение `126` · Перечисление `DataFormat`

Формат данных трафарета 8-битного беззнакового целого числа.

<a id="entry-6585040fa69c5f"></a>

### `DATA_FORMAT_D16_UNORM_S8_UINT`

Значение `127` · Перечисление `DataFormat`

16-битный беззнаковый формат данных с плавающей точкой глубины с нормализованным значением, плюс 8 бит трафарета в беззнаковом целочисленном формате. Значения для глубины находятся в диапазоне `[0.0, 1.0]`. Значения для трафарета находятся в диапазоне `[0, 255]`.

<a id="entry-497db9126c30a4"></a>

### `DATA_FORMAT_D24_UNORM_S8_UINT`

Значение `128` · Перечисление `DataFormat`

24-битный беззнаковый формат данных с плавающей точкой глубины с нормализованным значением, плюс 8 бит трафарета в беззнаковом целочисленном формате. Значения для глубины находятся в диапазоне `[0.0, 1.0]`. Значения для трафарета находятся в диапазоне `[0, 255]`.

<a id="entry-ac490944123a35"></a>

### `DATA_FORMAT_D32_SFLOAT_S8_UINT`

Значение `129` · Перечисление `DataFormat`

32-битный знаковый формат данных глубины с плавающей точкой, значение которого хранится как есть, плюс 8 бит трафарета в формате беззнакового целого числа. Значения для трафарета находятся в диапазоне `[0, 255]`.

<a id="entry-e591733651683d"></a>

### `DATA_FORMAT_BC1_RGB_UNORM_BLOCK`

Значение `130` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит красного канала, 6 бит зеленого канала и 5 бит синего канала. Используется сжатие текстур BC1 (также известное как S3TC DXT1).

<a id="entry-18ca39b4a1db38"></a>

### `DATA_FORMAT_BC1_RGB_SRGB_BLOCK`

Значение `131` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего каналов, сжатый в видеопамяти, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит для красного канала, 6 бит для зеленого канала и 5 бит для синего канала. Используется сжатие текстур BC1 (также известное как S3TC DXT1).

<a id="entry-3a1e7a8cc2f2d7"></a>

### `DATA_FORMAT_BC1_RGBA_UNORM_BLOCK`

Значение `132` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего/альфа-канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит красного канала, 6 бит зеленого канала, 5 бит синего канала и 1 бит альфа-канала. Используется сжатие текстур BC1 (также известное как S3TC DXT1).

<a id="entry-8b934cc057702b"></a>

### `DATA_FORMAT_BC1_RGBA_SRGB_BLOCK`

Значение `133` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего/альфа-канала, сжатый в видеопамяти, с нормализованными значениями и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит для красного канала, 6 бит для зеленого канала, 5 бит для синего канала и 1 бит для альфа-канала. Используется сжатие текстур BC1 (также известное как S3TC DXT1).

<a id="entry-262113ceeccb63"></a>

### `DATA_FORMAT_BC2_UNORM_BLOCK`

Значение `134` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего/альфа-канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит красного канала, 6 бит зеленого канала, 5 бит синего канала и 4 бита альфа-канала. Используется сжатие текстур BC2 (также известное как S3TC DXT3).

<a id="entry-58064a038ec399"></a>

### `DATA_FORMAT_BC2_SRGB_BLOCK`

Значение `135` · Перечисление `DataFormat`

Сжатый в видеопамяти формат данных беззнаковых каналов красного/зеленого/синего/альфа-канала с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит для красного канала, 6 бит для зеленого канала, 5 бит для синего канала и 4 бита для альфа-канала. Используется сжатие текстур BC2 (также известное как S3TC DXT3).

<a id="entry-b7e3d1bee7ffce"></a>

### `DATA_FORMAT_BC3_UNORM_BLOCK`

Значение `136` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего/альфа-канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит красного канала, 6 бит зеленого канала, 5 бит синего канала и 8 бит альфа-канала. Используется сжатие текстур BC3 (также известное как S3TC DXT5).

<a id="entry-b5d0628b2ad2d6"></a>

### `DATA_FORMAT_BC3_SRGB_BLOCK`

Значение `137` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего/альфа-канала, сжатый в видеопамяти, с нормализованными значениями и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 5 бит для красного канала, 6 бит для зеленого канала, 5 бит для синего канала и 8 бит для альфа-канала. Используется сжатие текстур BC3 (также известное как S3TC DXT5).

<a id="entry-bd7bd80530d09a"></a>

### `DATA_FORMAT_BC4_UNORM_BLOCK`

Значение `138` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 8 бит красного канала. Используется сжатие текстур BC4.

<a id="entry-6f850a027a2733"></a>

### `DATA_FORMAT_BC4_SNORM_BLOCK`

Значение `139` · Перечисление `DataFormat`

Формат данных красного канала со знаком, сжатый VRAM, с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`. Точность формата составляет 8 бит красного канала. Используется сжатие текстур BC4.

<a id="entry-1954f9f590fa3c"></a>

### `DATA_FORMAT_BC5_UNORM_BLOCK`

Значение `140` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет 8 бит красного канала и 8 бит зеленого канала. Используется сжатие текстур BC5 (также известное как S3TC RGTC).

<a id="entry-699e160e523880"></a>

### `DATA_FORMAT_BC5_SNORM_BLOCK`

Значение `141` · Перечисление `DataFormat`

Формат данных канала красного/зеленого со знаком, сжатый VRAM, с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`. Точность формата составляет 8 бит красного канала и 8 бит зеленого канала. Используется сжатие текстур BC5 (также известное как S3TC RGTC).

<a id="entry-72023c46471713"></a>

### `DATA_FORMAT_BC6H_UFLOAT_BLOCK`

Значение `142` · Перечисление `DataFormat`

Формат данных каналов красного/зеленого/синего цвета без знака, сжатый VRAM, с плавающей точкой, сохраненной как есть. Точность формата составляет от 10 до 13 бит для каналов красного/зеленого/синего цвета. Используется сжатие текстур BC6H (также известное как BPTC HDR).

<a id="entry-2e293355c8d6cf"></a>

### `DATA_FORMAT_BC6H_SFLOAT_BLOCK`

Значение `143` · Перечисление `DataFormat`

Формат данных канала красного/зеленого/синего со знаком, сжатый VRAM, с плавающей точкой, сохраненной как есть. Точность формата составляет от 10 до 13 бит для каналов красного/зеленого/синего. Используется сжатие текстур BC6H (также известное как BPTC HDR).

<a id="entry-0fa408201443c4"></a>

### `DATA_FORMAT_BC7_UNORM_BLOCK`

Значение `144` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего/альфа-канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет от 4 до 7 бит для красного/зеленого/синего каналов и от 0 до 8 бит для альфа-канала. Также известен как BPTC LDR.

<a id="entry-e1d7e8d5c96a9a"></a>

### `DATA_FORMAT_BC7_SRGB_BLOCK`

Значение `145` · Перечисление `DataFormat`

Формат данных красного/зеленого/синего/альфа-канала, сжатый в видеопамяти, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Точность формата составляет от 4 до 7 бит для красного/зеленого/синего каналов и от 0 до 8 бит для альфа-канала. Также известен как BPTC LDR.

<a id="entry-4cd6e7f6ddab63"></a>

### `DATA_FORMAT_ETC2_R8G8B8_UNORM_BLOCK`

Значение `146` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных каналов красного/зеленого/синего с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие текстур ETC2.

<a id="entry-8657049ae3e253"></a>

### `DATA_FORMAT_ETC2_R8G8B8_SRGB_BLOCK`

Значение `147` · Перечисление `DataFormat`

Сжатые в видеопамяти данные каналов красного/зеленого/синего цвета без знака, с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Используется текстурное сжатие ETC2.

<a id="entry-ebe4035871a8f2"></a>

### `DATA_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK`

Значение `148` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего/альфа-канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Красный/зеленый/синий используют 8-битную точность каждый, а альфа использует 1-битную точность. Используется сжатие текстур ETC2.

<a id="entry-c4bf42a18a464d"></a>

### `DATA_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK`

Значение `149` · Перечисление `DataFormat`

Сжатые в видеопамяти данные беззнаковых каналов красного/зеленого/синего/альфа-канала с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Красный/зеленый/синий каналы используют 8-битную точность каждый, а альфа-канал — 1-битную точность. Используется текстурное сжатие ETC2.

<a id="entry-0fbd6a6b9e3031"></a>

### `DATA_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK`

Значение `150` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных красного/зеленого/синего/альфа-канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Красный/зеленый/синий используют 8 бит точности каждый, а альфа использует 8 бит точности. Используется сжатие текстур ETC2.

<a id="entry-416cf453db2590"></a>

### `DATA_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK`

Значение `151` · Перечисление `DataFormat`

Сжатые в видеопамяти данные беззнаковых каналов красного/зеленого/синего/альфа-канала с нормализованным значением и нелинейным кодированием sRGB. Значения находятся в диапазоне `[0.0, 1.0]`. Красный/зеленый/синий каналы используют по 8 бит точности каждый, а альфа-канал — также 8 бит точности. Используется текстурное сжатие ETC2.

<a id="entry-ac7d0d7dd421e9"></a>

### `DATA_FORMAT_EAC_R11_UNORM_BLOCK`

Значение `152` · Перечисление `DataFormat`

11-битный сжатый VRAM беззнаковый формат данных красного канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие текстур ETC2.

<a id="entry-311243099a88bc"></a>

### `DATA_FORMAT_EAC_R11_SNORM_BLOCK`

Значение `153` · Перечисление `DataFormat`

11-битный сжатый VRAM-компрессированный формат данных красного канала со знаком и нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`. Используется сжатие текстур ETC2.

<a id="entry-1e2f56329ef849"></a>

### `DATA_FORMAT_EAC_R11G11_UNORM_BLOCK`

Значение `154` · Перечисление `DataFormat`

11-битный сжатый VRAM беззнаковый формат данных красного/зеленого канала с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие текстур ETC2.

<a id="entry-097d75e499aa2c"></a>

### `DATA_FORMAT_EAC_R11G11_SNORM_BLOCK`

Значение `155` · Перечисление `DataFormat`

11-битный сжатый VRAM-компрессированный формат данных красного/зеленого канала с нормализованным значением. Значения находятся в диапазоне `[-1.0, 1.0]`. Используется сжатие текстур ETC2.

<a id="entry-ad883e646b219f"></a>

### `DATA_FORMAT_ASTC_4x4_UNORM_BLOCK`

Значение `156` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 4×4 (наивысшее качество). Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-c546ec46b1ab05"></a>

### `DATA_FORMAT_ASTC_4x4_SRGB_BLOCK`

Значение `157` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 4×4 (наивысшее качество). Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-bbacb4c6fe10a0"></a>

### `DATA_FORMAT_ASTC_5x4_UNORM_BLOCK`

Значение `158` · Перечисление `DataFormat`

Формат данных с плавающей точкой без знака, сжатый VRAM, с нормализованным значением, упакованный в блоки 5×4. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-dbd5255078cab7"></a>

### `DATA_FORMAT_ASTC_5x4_SRGB_BLOCK`

Значение `159` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 5×4. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-52d7fff4ff1f79"></a>

### `DATA_FORMAT_ASTC_5x5_UNORM_BLOCK`

Значение `160` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 5×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-5e266b8787b102"></a>

### `DATA_FORMAT_ASTC_5x5_SRGB_BLOCK`

Значение `161` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 5×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-dbac494bb5fe79"></a>

### `DATA_FORMAT_ASTC_6x5_UNORM_BLOCK`

Значение `162` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 6×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-8b4a5d4f967a89"></a>

### `DATA_FORMAT_ASTC_6x5_SRGB_BLOCK`

Значение `163` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 6×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-00b9a8cbb88658"></a>

### `DATA_FORMAT_ASTC_6x6_UNORM_BLOCK`

Значение `164` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 6×6. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-cb19813e2c0c96"></a>

### `DATA_FORMAT_ASTC_6x6_SRGB_BLOCK`

Значение `165` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 6×6. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-c210799ed76b51"></a>

### `DATA_FORMAT_ASTC_8x5_UNORM_BLOCK`

Значение `166` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 8×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-30cf2d145a9741"></a>

### `DATA_FORMAT_ASTC_8x5_SRGB_BLOCK`

Значение `167` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 8×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-f6e3a468106eed"></a>

### `DATA_FORMAT_ASTC_8x6_UNORM_BLOCK`

Значение `168` · Перечисление `DataFormat`

Формат данных с плавающей точкой без знака, сжатый VRAM, с нормализованным значением, упакованный в блоки 8×6. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-4e4569133edbf3"></a>

### `DATA_FORMAT_ASTC_8x6_SRGB_BLOCK`

Значение `169` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 8×6. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-fbdac8b2d71347"></a>

### `DATA_FORMAT_ASTC_8x8_UNORM_BLOCK`

Значение `170` · Перечисление `DataFormat`

Формат данных с плавающей точкой без знака, сжатый VRAM, с нормализованным значением, упакованный в блоки 8×8. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-a897d35d878aec"></a>

### `DATA_FORMAT_ASTC_8x8_SRGB_BLOCK`

Значение `171` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 8×8. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-e2e0a2e7a29749"></a>

### `DATA_FORMAT_ASTC_10x5_UNORM_BLOCK`

Значение `172` · Перечисление `DataFormat`

Формат данных с плавающей точкой без знака, сжатый VRAM, с нормализованным значением, упакованный в блоки 10×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-e8f775de245176"></a>

### `DATA_FORMAT_ASTC_10x5_SRGB_BLOCK`

Значение `173` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 10×5. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-f01fccd963a92a"></a>

### `DATA_FORMAT_ASTC_10x6_UNORM_BLOCK`

Значение `174` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 10×6. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-5f166aa865e98f"></a>

### `DATA_FORMAT_ASTC_10x6_SRGB_BLOCK`

Значение `175` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 10×6. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-5ce4f452c0657c"></a>

### `DATA_FORMAT_ASTC_10x8_UNORM_BLOCK`

Значение `176` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в блоки 10×8. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-439b997b74726c"></a>

### `DATA_FORMAT_ASTC_10x8_SRGB_BLOCK`

Значение `177` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 10×8. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-35489c5dde582f"></a>

### `DATA_FORMAT_ASTC_10x10_UNORM_BLOCK`

Значение `178` · Перечисление `DataFormat`

Сжатый VRAM беззнаковый формат данных с плавающей точкой с нормализованным значением, упакованный в блоки 10×10. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-de26c101d881a2"></a>

### `DATA_FORMAT_ASTC_10x10_SRGB_BLOCK`

Значение `179` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 10×10. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-8fc4970fd5518f"></a>

### `DATA_FORMAT_ASTC_12x10_UNORM_BLOCK`

Значение `180` · Перечисление `DataFormat`

Формат данных с плавающей точкой без знака, сжатый VRAM, с нормализованным значением, упакованный в блоки 12×10. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-7467d1f6ba6bae"></a>

### `DATA_FORMAT_ASTC_12x10_SRGB_BLOCK`

Значение `181` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в блоки 12×10. Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-3238be95af30ba"></a>

### `DATA_FORMAT_ASTC_12x12_UNORM_BLOCK`

Значение `182` · Перечисление `DataFormat`

Формат данных без знака с плавающей точкой, сжатый VRAM, с нормализованным значением, упакованный в 12 блоков (самое низкое качество). Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-bccb2397acfe74"></a>

### `DATA_FORMAT_ASTC_12x12_SRGB_BLOCK`

Значение `183` · Перечисление `DataFormat`

Сжатые в видеопамяти данные в формате беззнаковых чисел с плавающей запятой, нормализованные значения и нелинейное кодирование sRGB, упакованные в 12 блоков (наименьшее качество). Значения находятся в диапазоне `[0.0, 1.0]`. Используется сжатие ASTC.

<a id="entry-573b7a19218a4f"></a>

### `DATA_FORMAT_G8B8G8R8_422_UNORM`

Значение `184` · Перечисление `DataFormat`

Формат данных зеленого/синего/красного каналов без знака с плавающей точкой, 8 бит на канал, с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-1c535d5536c93c"></a>

### `DATA_FORMAT_B8G8R8G8_422_UNORM`

Значение `185` · Перечисление `DataFormat`

Формат данных синего/зеленого/красного канала без знака с плавающей точкой 8 бит на канал с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-1762cac665a44f"></a>

### `DATA_FORMAT_G8_B8_R8_3PLANE_420_UNORM`

Значение `186` · Перечисление `DataFormat`

8-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, хранящиеся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-f25ad332177678"></a>

### `DATA_FORMAT_G8_B8R8_2PLANE_420_UNORM`

Значение `187` · Перечисление `DataFormat`

8-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, хранящиеся в 2 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-9ba8eb8029893a"></a>

### `DATA_FORMAT_G8_B8_R8_3PLANE_422_UNORM`

Значение `188` · Перечисление `DataFormat`

8-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, хранящиеся в 2 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-af58ebc3b63375"></a>

### `DATA_FORMAT_G8_B8R8_2PLANE_422_UNORM`

Значение `189` · Перечисление `DataFormat`

8-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, хранящиеся в 2 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-b870f557560812"></a>

### `DATA_FORMAT_G8_B8_R8_3PLANE_444_UNORM`

Значение `190` · Перечисление `DataFormat`

8-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, хранящиеся в 3 отдельных плоскостях. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-a51be2c34dfeb6"></a>

### `DATA_FORMAT_R10X6_UNORM_PACK16`

Значение `191` · Перечисление `DataFormat`

10-бит на канал беззнаковых данных с плавающей точкой красного канала с нормализованным значением, плюс 6 неиспользуемых бит, упакованных в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-8ff5c4f29e8cc4"></a>

### `DATA_FORMAT_R10X6G10X6_UNORM_2PACK16`

Значение `192` · Перечисление `DataFormat`

10-бит на канал беззнаковых данных с плавающей точкой красного/зеленого каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованных в 2×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-90c38c84c8f71b"></a>

### `DATA_FORMAT_R10X6G10X6B10X6A10X6_UNORM_4PACK16`

Значение `193` · Перечисление `DataFormat`

10-бит на канал беззнаковых данных с плавающей точкой красного/зеленого/синего/альфа-канала с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованных в 4×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-5eec7484a6f385"></a>

### `DATA_FORMAT_G10X6B10X6G10X6R10X6_422_UNORM_4PACK16`

Значение `194` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/зеленого/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованные в 4×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала). Зеленый канал указан дважды, но содержит разные значения, что позволяет представить его в полном разрешении.

<a id="entry-23c3dd33e4ec9b"></a>

### `DATA_FORMAT_B10X6G10X6R10X6G10X6_422_UNORM_4PACK16`

Значение `195` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой синего/зеленого/красного/зеленого каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованные в 4×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала). Зеленый канал указан дважды, но содержит разные значения, что позволяет представить его в полном разрешении.

<a id="entry-588875a3423e3c"></a>

### `DATA_FORMAT_G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16`

Значение `196` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 2 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-62787e8a61fc2a"></a>

### `DATA_FORMAT_G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16`

Значение `197` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 2 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-85716bd3ef6f20"></a>

### `DATA_FORMAT_G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16`

Значение `198` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-89688357829067"></a>

### `DATA_FORMAT_G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16`

Значение `199` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 3 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-24adc793360816"></a>

### `DATA_FORMAT_G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16`

Значение `200` · Перечисление `DataFormat`

10-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-a6eefab87c5b17"></a>

### `DATA_FORMAT_R12X4_UNORM_PACK16`

Значение `201` · Перечисление `DataFormat`

12-бит на канал беззнаковых данных с плавающей точкой красного канала с нормализованным значением, плюс 6 неиспользуемых бит, упакованных в 16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-2af1fe4d4a9f12"></a>

### `DATA_FORMAT_R12X4G12X4_UNORM_2PACK16`

Значение `202` · Перечисление `DataFormat`

12-бит на канал беззнаковых данных с плавающей точкой красного/зеленого каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованных в 2×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-f7b51f53eb6adc"></a>

### `DATA_FORMAT_R12X4G12X4B12X4A12X4_UNORM_4PACK16`

Значение `203` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой красного/зеленого/синего/альфа-канала с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованные в 4×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-a20f41e5f15979"></a>

### `DATA_FORMAT_G12X4B12X4G12X4R12X4_422_UNORM_4PACK16`

Значение `204` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/зеленого/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованные в 4×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала). Зеленый канал указан дважды, но содержит разные значения, что позволяет представить его в полном разрешении.

<a id="entry-59ea19afc42302"></a>

### `DATA_FORMAT_B12X4G12X4R12X4G12X4_422_UNORM_4PACK16`

Значение `205` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой синего/зеленого/красного/зеленого каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала, упакованные в 4×16 бит. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала). Зеленый канал указан дважды, но содержит разные значения, что позволяет представить его в полном разрешении.

<a id="entry-090e09089e71f5"></a>

### `DATA_FORMAT_G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16`

Значение `206` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 2 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-9b4228108fbd9a"></a>

### `DATA_FORMAT_G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16`

Значение `207` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 2 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-2706d0bcb93d16"></a>

### `DATA_FORMAT_G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16`

Значение `208` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-1f83917a0fd860"></a>

### `DATA_FORMAT_G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16`

Значение `209` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 3 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-3eca38b536a438"></a>

### `DATA_FORMAT_G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16`

Значение `210` · Перечисление `DataFormat`

12-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Упакованы в 3×16 бит и хранятся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-d21ba5a7984cf4"></a>

### `DATA_FORMAT_G16B16G16R16_422_UNORM`

Значение `211` · Перечисление `DataFormat`

Формат данных зеленого/синего/красного каналов без знака с плавающей точкой 16 бит на канал с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-1d764075aeedec"></a>

### `DATA_FORMAT_B16G16R16G16_422_UNORM`

Значение `212` · Перечисление `DataFormat`

Формат данных синего/зеленого/красного каналов без знака с плавающей точкой 16 бит на канал с нормализованным значением. Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-f982f383a6b05c"></a>

### `DATA_FORMAT_G16_B16_R16_3PLANE_420_UNORM`

Значение `213` · Перечисление `DataFormat`

16-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Хранятся в 2 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-30bf01f03e8b7c"></a>

### `DATA_FORMAT_G16_B16R16_2PLANE_420_UNORM`

Значение `214` · Перечисление `DataFormat`

16-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Хранятся в 2 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным и вертикальным разрешением (т. е. 2×2 соседних пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-15df339ccc1552"></a>

### `DATA_FORMAT_G16_B16_R16_3PLANE_422_UNORM`

Значение `215` · Перечисление `DataFormat`

16-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Хранятся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-8524b1a768caa3"></a>

### `DATA_FORMAT_G16_B16R16_2PLANE_422_UNORM`

Значение `216` · Перечисление `DataFormat`

16-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Хранятся в 3 отдельных плоскостях (зеленый + синий/красный). Значения находятся в диапазоне `[0.0, 1.0]`. Данные синего и красного каналов хранятся с уменьшенным вдвое горизонтальным разрешением (т. е. 2 горизонтально смежных пикселя будут иметь одинаковое значение для синего/красного канала).

<a id="entry-6a24757f02d9c0"></a>

### `DATA_FORMAT_G16_B16_R16_3PLANE_444_UNORM`

Значение `217` · Перечисление `DataFormat`

16-битные на канал беззнаковые данные с плавающей точкой зеленого/синего/красного каналов с нормализованным значением, плюс 6 неиспользуемых бит после каждого канала. Хранятся в 3 отдельных плоскостях (зеленый + синий + красный). Значения находятся в диапазоне `[0.0, 1.0]`.

<a id="entry-2f3557fccc4c8b"></a>

### `DATA_FORMAT_ASTC_4x4_SFLOAT_BLOCK`

Значение `218` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 4 × 4 текселей.

<a id="entry-418aaabdc2f351"></a>

### `DATA_FORMAT_ASTC_5x4_SFLOAT_BLOCK`

Значение `219` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 5 × 4 текселей.

<a id="entry-a419506b4b8522"></a>

### `DATA_FORMAT_ASTC_5x5_SFLOAT_BLOCK`

Значение `220` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 5 × 5 текселей.

<a id="entry-03e0e146c960b2"></a>

### `DATA_FORMAT_ASTC_6x5_SFLOAT_BLOCK`

Значение `221` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 6 × 5 текселей.

<a id="entry-f7ad050296580c"></a>

### `DATA_FORMAT_ASTC_6x6_SFLOAT_BLOCK`

Значение `222` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 6 × 6 текселей.

<a id="entry-3c1f58c909e066"></a>

### `DATA_FORMAT_ASTC_8x5_SFLOAT_BLOCK`

Значение `223` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 8 × 5 текселей.

<a id="entry-c45f0aa644a395"></a>

### `DATA_FORMAT_ASTC_8x6_SFLOAT_BLOCK`

Значение `224` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 8 × 6 текселей.

<a id="entry-14d0557b6da389"></a>

### `DATA_FORMAT_ASTC_8x8_SFLOAT_BLOCK`

Значение `225` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 8 × 8 текселей.

<a id="entry-006424de740071"></a>

### `DATA_FORMAT_ASTC_10x5_SFLOAT_BLOCK`

Значение `226` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 10 × 5 текселей.

<a id="entry-fe2076d1cce0d0"></a>

### `DATA_FORMAT_ASTC_10x6_SFLOAT_BLOCK`

Значение `227` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 10 × 6 текселей.

<a id="entry-7a0f9a2b12bc5c"></a>

### `DATA_FORMAT_ASTC_10x8_SFLOAT_BLOCK`

Значение `228` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 10 × 8 текселей.

<a id="entry-575194dc540f33"></a>

### `DATA_FORMAT_ASTC_10x10_SFLOAT_BLOCK`

Значение `229` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 10 × 10 текселей.

<a id="entry-55e2817f591f41"></a>

### `DATA_FORMAT_ASTC_12x10_SFLOAT_BLOCK`

Значение `230` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 12 × 10 текселей.

<a id="entry-dce1c56195e78f"></a>

### `DATA_FORMAT_ASTC_12x12_SFLOAT_BLOCK`

Значение `231` · Перечисление `DataFormat`

Формат ASTC с компонентами с плавающей точкой и блоком 12 × 12 текселей.

<a id="entry-2fd4562c7e7f6d"></a>

### `DATA_FORMAT_MAX`

Значение `232` · Перечисление `DataFormat`

Представляет размер перечисления `DataFormat`.

<a id="entry-21e1bccc00f2ba"></a>

### `BARRIER_MASK_VERTEX`

Значение `1` · Перечисление `BarrierMask` · Битовая маска `true`

Барьерная маска вершинного шейдера.

<a id="entry-108d6fe90db936"></a>

### `BARRIER_MASK_FRAGMENT`

Значение `8` · Перечисление `BarrierMask` · Битовая маска `true`

Маска барьера фрагментного шейдера.

<a id="entry-7b68bf3603ab7c"></a>

### `BARRIER_MASK_COMPUTE`

Значение `2` · Перечисление `BarrierMask` · Битовая маска `true`

Вычислить барьерную маску.

<a id="entry-7aef701a492dc5"></a>

### `BARRIER_MASK_TRANSFER`

Значение `4` · Перечисление `BarrierMask` · Битовая маска `true`

Перенос барьерной маски.

<a id="entry-118732e6fb9df0"></a>

### `BARRIER_MASK_RASTER`

Значение `9` · Перечисление `BarrierMask` · Битовая маска `true`

Маска растрового барьера (вершина и фрагмент). Эквивалентно `BARRIER_MASK_VERTEX | BARRIER_MASK_FRAGMENT`.

<a id="entry-774dd1058f8a0c"></a>

### `BARRIER_MASK_ALL_BARRIERS`

Значение `32767` · Перечисление `BarrierMask` · Битовая маска `true`

Барьерная маска для всех типов (вершинная, фрагментная, вычислительная, трансферная).

<a id="entry-bd129fc7ad6b85"></a>

### `BARRIER_MASK_NO_BARRIER`

Значение `32768` · Перечисление `BarrierMask` · Битовая маска `true`

Никаких барьеров для любого типа.

<a id="entry-7acb03dec78f2c"></a>

### `TEXTURE_TYPE_1D`

Значение `0` · Перечисление `TextureType`

Одномерная текстура.

<a id="entry-2499b441b82c7c"></a>

### `TEXTURE_TYPE_2D`

Значение `1` · Перечисление `TextureType`

2-мерная текстура.

<a id="entry-4db99c887f4b12"></a>

### `TEXTURE_TYPE_3D`

Значение `2` · Перечисление `TextureType`

3-мерная текстура.

<a id="entry-5708fa21b74daf"></a>

### `TEXTURE_TYPE_CUBE`

Значение `3` · Перечисление `TextureType`

Текстура [Cubemap](type-Cubemap.md).

<a id="entry-9aa9717f85511d"></a>

### `TEXTURE_TYPE_1D_ARRAY`

Значение `4` · Перечисление `TextureType`

Массив одномерных текстур.

<a id="entry-d23a548c2f5b27"></a>

### `TEXTURE_TYPE_2D_ARRAY`

Значение `5` · Перечисление `TextureType`

Массив двумерных текстур.

<a id="entry-fb1a1d813fbc54"></a>

### `TEXTURE_TYPE_CUBE_ARRAY`

Значение `6` · Перечисление `TextureType`

Массив текстур [Cubemap](type-Cubemap.md).

<a id="entry-952c333bcefbbe"></a>

### `TEXTURE_TYPE_MAX`

Значение `7` · Перечисление `TextureType`

Представляет размер перечисления `TextureType`.

<a id="entry-4d7d6564081227"></a>

### `TEXTURE_SAMPLES_1`

Значение `0` · Перечисление `TextureSamples`

Выполнить 1 выборку текстуры (это самый быстрый, но и самый низкокачественный способ сглаживания).

<a id="entry-718687304bc2ed"></a>

### `TEXTURE_SAMPLES_2`

Значение `1` · Перечисление `TextureSamples`

Выполните 2 образца текстуры.

<a id="entry-ed4fcafb630302"></a>

### `TEXTURE_SAMPLES_4`

Значение `2` · Перечисление `TextureSamples`

Выполните 4 образца текстуры.

<a id="entry-8fc9ac678ee7cb"></a>

### `TEXTURE_SAMPLES_8`

Значение `3` · Перечисление `TextureSamples`

Выполнить 8 выборок текстур. Не поддерживается на мобильных GPU (включая Apple Silicon).

<a id="entry-97db8551063836"></a>

### `TEXTURE_SAMPLES_16`

Значение `4` · Перечисление `TextureSamples`

Выполнить 16 выборок текстур. Не поддерживается на мобильных GPU и многих настольных GPU.

<a id="entry-253331eba29a96"></a>

### `TEXTURE_SAMPLES_32`

Значение `5` · Перечисление `TextureSamples`

Выполнить 32 выборки текстур. Не поддерживается большинством графических процессоров.

<a id="entry-a3e64d355327b2"></a>

### `TEXTURE_SAMPLES_64`

Значение `6` · Перечисление `TextureSamples`

Выполнить 64 выборки текстур (это самый медленный, но самый качественный способ сглаживания). Не поддерживается большинством графических процессоров.

<a id="entry-0fbf36aa26852c"></a>

### `TEXTURE_SAMPLES_MAX`

Значение `7` · Перечисление `TextureSamples`

Представляет размер перечисления `TextureSamples`.

<a id="entry-b8957de9569b80"></a>

### `TEXTURE_USAGE_SAMPLING_BIT`

Значение `1` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно отобрать (взять на пробу).

<a id="entry-8d635b4badedeb"></a>

### `TEXTURE_USAGE_COLOR_ATTACHMENT_BIT`

Значение `2` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно использовать в качестве цветового приложения в буфере кадра.

<a id="entry-755e5c075f33db"></a>

### `TEXTURE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT`

Значение `4` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно использовать в качестве глубинного/трафаретного приложения в буфере кадра.

<a id="entry-cc8f8f294cac34"></a>

### `TEXTURE_USAGE_DEPTH_RESOLVE_ATTACHMENT_BIT`

Значение `4096` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно использовать в качестве параметра разрешения глубины/трафарета в буфере кадров.

<a id="entry-33a062ab321d9e"></a>

### `TEXTURE_USAGE_STORAGE_BIT`

Значение `8` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно использовать как [образ для хранения](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#descriptorsets-storageimage).

<a id="entry-835cdaa52746e5"></a>

### `TEXTURE_USAGE_STORAGE_ATOMIC_BIT`

Значение `16` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно использовать как [образ хранилища](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#descriptorsets-storageimage) с поддержкой атомарных операций.

<a id="entry-8f43734298af66"></a>

### `TEXTURE_USAGE_CPU_READ_BIT`

Значение `32` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно считать обратно на ЦП с помощью `texture_get_data` быстрее, чем без этого бита, поскольку она всегда хранится в системной памяти.

<a id="entry-647a754cb6c061"></a>

### `TEXTURE_USAGE_CAN_UPDATE_BIT`

Значение `64` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно обновить с помощью `texture_update`.

<a id="entry-dede157965e4fe"></a>

### `TEXTURE_USAGE_CAN_COPY_FROM_BIT`

Значение `128` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстура может быть источником для `texture_copy`.

<a id="entry-f4f747cd026b11"></a>

### `TEXTURE_USAGE_CAN_COPY_TO_BIT`

Значение `256` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстура может быть местом назначения для `texture_copy`.

<a id="entry-cbf3bc985cea31"></a>

### `TEXTURE_USAGE_INPUT_ATTACHMENT_BIT`

Значение `512` · Перечисление `TextureUsageBits` · Битовая маска `true`

Текстуру можно использовать как [входное вложение](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#descriptorsets-inputattachment) в буфере кадра.

<a id="entry-1b4dde44ed64cb"></a>

### `TEXTURE_SWIZZLE_IDENTITY`

Значение `0` · Перечисление `TextureSwizzle`

Верните выбранное значение как есть.

<a id="entry-37f2d9b7adde80"></a>

### `TEXTURE_SWIZZLE_ZERO`

Значение `1` · Перечисление `TextureSwizzle`

Всегда возвращайте `0.0` при выборке.

<a id="entry-b700e68b772d8b"></a>

### `TEXTURE_SWIZZLE_ONE`

Значение `2` · Перечисление `TextureSwizzle`

Всегда возвращайте `1.0` при выборке.

<a id="entry-88b1bafd564ebe"></a>

### `TEXTURE_SWIZZLE_R`

Значение `3` · Перечисление `TextureSwizzle`

Возьмите образец красного цветового канала.

<a id="entry-6bcd6d090ad110"></a>

### `TEXTURE_SWIZZLE_G`

Значение `4` · Перечисление `TextureSwizzle`

Возьмите образец зеленого цветового канала.

<a id="entry-580f26a756a861"></a>

### `TEXTURE_SWIZZLE_B`

Значение `5` · Перечисление `TextureSwizzle`

Возьмите образец синего цветового канала.

<a id="entry-726f255167b686"></a>

### `TEXTURE_SWIZZLE_A`

Значение `6` · Перечисление `TextureSwizzle`

Образец альфа-канала.

<a id="entry-a9a992c5aa32e1"></a>

### `TEXTURE_SWIZZLE_MAX`

Значение `7` · Перечисление `TextureSwizzle`

Представляет размер перечисления `TextureSwizzle`.

<a id="entry-139c784c4b55c4"></a>

### `TEXTURE_SLICE_2D`

Значение `0` · Перечисление `TextureSliceType`

Двухмерный срез текстуры.

<a id="entry-edbe73699907fa"></a>

### `TEXTURE_SLICE_CUBEMAP`

Значение `1` · Перечисление `TextureSliceType`

Кусочек текстуры кубической карты.

<a id="entry-cbf6329b79e7c4"></a>

### `TEXTURE_SLICE_3D`

Значение `2` · Перечисление `TextureSliceType`

Трехмерный срез текстуры.

<a id="entry-8bca2e57931b2d"></a>

### `SAMPLER_FILTER_NEAREST`

Значение `0` · Перечисление `SamplerFilter`

Фильтрация сэмплера ближайшего соседа. Выборка с более высоким разрешением, чем у источника, приведет к пикселизированному виду.

<a id="entry-9138198ca52c69"></a>

### `SAMPLER_FILTER_LINEAR`

Значение `1` · Перечисление `SamplerFilter`

Фильтрация билинейного сэмплера. Выборка с более высоким разрешением, чем у источника, приведет к размытому виду.

<a id="entry-7a428afd424027"></a>

### `SAMPLER_REPEAT_MODE_REPEAT`

Значение `0` · Перечисление `SamplerRepeatMode`

Образец с включенным повторением.

<a id="entry-7cf459f4260ab1"></a>

### `SAMPLER_REPEAT_MODE_MIRRORED_REPEAT`

Значение `1` · Перечисление `SamplerRepeatMode`

Сэмпл с включенным зеркальным повторением. При сэмплировании за пределами диапазона `[0.0, 1.0]` возвращает зеркальную версию сэмплера. Эта зеркальная версия зеркалируется снова, если сэмплирование происходит дальше, при этом шаблон повторяется бесконечно.

<a id="entry-a9f8b59989b97b"></a>

### `SAMPLER_REPEAT_MODE_CLAMP_TO_EDGE`

Значение `2` · Перечисление `SamplerRepeatMode`

Образец с отключенным повторением. При выборке за пределами диапазона `[0.0, 1.0]` вернуть цвет последнего пикселя на краю.

<a id="entry-c78190bb8035b5"></a>

### `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`

Значение `3` · Перечисление `SamplerRepeatMode`

Образец с отключенным повторением. При выборке за пределами диапазона `[0.0, 1.0]` верните указанный элемент `RDSamplerState.border_color`.

<a id="entry-7eb58d8c2d67db"></a>

### `SAMPLER_REPEAT_MODE_MIRROR_CLAMP_TO_EDGE`

Значение `4` · Перечисление `SamplerRepeatMode`

Выборка с включенным зеркальным повторением, но только один раз. При выборке в диапазоне `[-1.0, 0.0]` вернуть зеркальную версию выборки. При выборке за пределами диапазона `[-1.0, 1.0]` вернуть цвет последнего пикселя на краю.

<a id="entry-d49835a5f9dfb1"></a>

### `SAMPLER_REPEAT_MODE_MAX`

Значение `5` · Перечисление `SamplerRepeatMode`

Представляет размер перечисления `SamplerRepeatMode`.

<a id="entry-675e645d5fae13"></a>

### `SAMPLER_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK`

Значение `0` · Перечисление `SamplerBorderColor`

Возвращает прозрачный черный цвет с плавающей точкой при выборке за пределами диапазона `[0.0, 1.0]`. Эффективно только в том случае, если режим повтора сэмплера равен `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`.

<a id="entry-03335c1ea84a1c"></a>

### `SAMPLER_BORDER_COLOR_INT_TRANSPARENT_BLACK`

Значение `1` · Перечисление `SamplerBorderColor`

Возвращает целочисленный прозрачный чёрный цвет при сэмплировании вне диапазона `[0.0, 1.0]`. Действует только если режим повторения сэмплера — `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`.

<a id="entry-7548fe81158a87"></a>

### `SAMPLER_BORDER_COLOR_FLOAT_OPAQUE_BLACK`

Значение `2` · Перечисление `SamplerBorderColor`

Возвращает непрозрачный черный цвет с плавающей точкой при выборке за пределами диапазона `[0.0, 1.0]`. Эффективно только в том случае, если режим повтора сэмплера равен `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`.

<a id="entry-113489950ccc52"></a>

### `SAMPLER_BORDER_COLOR_INT_OPAQUE_BLACK`

Значение `3` · Перечисление `SamplerBorderColor`

Возвращает целочисленный непрозрачный чёрный цвет при выборке за пределами диапазона `[0.0, 1.0]`. Действует только если режим повторения сэмплера — `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`.

<a id="entry-bf125cd20be968"></a>

### `SAMPLER_BORDER_COLOR_FLOAT_OPAQUE_WHITE`

Значение `4` · Перечисление `SamplerBorderColor`

Возвращает непрозрачный белый цвет с плавающей точкой при выборке за пределами диапазона `[0.0, 1.0]`. Эффективно только в том случае, если режим повтора сэмплера равен `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`.

<a id="entry-95a6c42f258e2a"></a>

### `SAMPLER_BORDER_COLOR_INT_OPAQUE_WHITE`

Значение `5` · Перечисление `SamplerBorderColor`

Возвращает целочисленный непрозрачный белый цвет при выборке за пределами диапазона `[0.0, 1.0]`. Действует только если режим повторения сэмплера — `SAMPLER_REPEAT_MODE_CLAMP_TO_BORDER`.

<a id="entry-87125ae26aad32"></a>

### `SAMPLER_BORDER_COLOR_MAX`

Значение `6` · Перечисление `SamplerBorderColor`

Представляет размер перечисления `SamplerBorderColor`.

<a id="entry-9fdeb289b9b268"></a>

### `VERTEX_FREQUENCY_VERTEX`

Значение `0` · Перечисление `VertexFrequency`

Адресация атрибутов вершин является функцией вершины. Это используется для указания скорости, с которой атрибуты вершин извлекаются из буферов.

<a id="entry-bffcd47e97c968"></a>

### `VERTEX_FREQUENCY_INSTANCE`

Значение `1` · Перечисление `VertexFrequency`

Адресация атрибутов вершин является функцией индекса экземпляра. Это используется для указания скорости, с которой атрибуты вершин извлекаются из буферов.

<a id="entry-a9b47fb74c69c6"></a>

### `INDEX_BUFFER_FORMAT_UINT16`

Значение `0` · Перечисление `IndexBufferFormat`

Буфер индекса в формате 16-битного целого числа без знака. Это ограничивает максимальный индекс, который может быть указан, до `65535`.

<a id="entry-c8487e95e0e37b"></a>

### `INDEX_BUFFER_FORMAT_UINT32`

Значение `1` · Перечисление `IndexBufferFormat`

Буфер индекса в формате 32-битного целого числа без знака. Это ограничивает максимальный индекс, который может быть указан, до `4294967295`.

<a id="entry-159636d3e55acb"></a>

### `STORAGE_BUFFER_USAGE_DISPATCH_INDIRECT`

Значение `1` · Перечисление `StorageBufferUsage` · Битовая маска `true`

Разрешает использовать буфер как источник параметров непрямого запуска вычислительной работы.

<a id="entry-4d83452985d496"></a>

### `BUFFER_CREATION_DEVICE_ADDRESS_BIT`

Значение `1` · Перечисление `BufferCreationBits` · Битовая маска `true`

При желании установите этот флаг, если хотите использовать функционал `buffer_get_device_address`. Сначала необходимо проверить, поддерживает ли его графический процессор:



```gdscript
rd = RenderingServer.get_rendering_device()

if rd.has_feature(RenderingDevice.SUPPORTS_BUFFER_DEVICE_ADDRESS):
	storage_buffer = rd.storage_buffer_create(bytes.size(), bytes, RenderingDevice.STORAGE_BUFFER_USAGE_SHADER_DEVICE_ADDRESS)
	storage_buffer_address = rd.buffer_get_device_address(storage_buffer)
```

<a id="entry-74fcf2f7944a6f"></a>

### `BUFFER_CREATION_AS_STORAGE_BIT`

Значение `2` · Перечисление `BufferCreationBits` · Битовая маска `true`

Установите этот флаг, чтобы он был создан как хранилище. Это полезно, если Compute Shaders требуется доступ (для чтения или записи) к буферу, например, скелетные анимации обрабатываются в Compute Shaders, которым требуется доступ к вершинным буферам, чтобы впоследствии использоваться вершинными шейдерами как часть обычного конвейера растеризации.

<a id="entry-ceb2d3b72f4036"></a>

### `BUFFER_CREATION_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT`

Значение `8` · Перечисление `BufferCreationBits` · Битовая маска `true`

Позволяет использовать этот буфер в качестве входных данных для операции построения структуры ускорения. Перед использованием необходимо убедиться, что графический процессор поддерживает эту функцию:



```gdscript
rd = RenderingServer.get_rendering_device()

if rd.has_feature(RenderingDevice.SUPPORTS_RAYTRACING_PIPELINE):
    storage_buffer = rd.storage_buffer_create(bytes.size(), bytes, RenderingDevice.BUFFER_CREATION_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT)
```

**experimental** 

<a id="entry-011e17743df9d0"></a>

### `ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT`

Значение `1` · Перечисление `AccelerationStructureFlagBits` · Битовая маска `true`

Позволяет обновлять структуру, чтобы она обновлялась после ее создания.

**experimental** 

<a id="entry-9ba4bfe265af7e"></a>

### `ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT`

Значение `2` · Перечисление `AccelerationStructureFlagBits` · Битовая маска `true`

Позволяет уплотнить структуру ускорения для уменьшения использования памяти после ее создания.

**experimental** 

<a id="entry-c80089b3bdebe8"></a>

### `ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT`

Значение `4` · Перечисление `AccelerationStructureFlagBits` · Битовая маска `true`

При построении структуры ускорения приоритет отдается производительности обхода лучей, а не производительности построения.

**experimental** 

<a id="entry-4a2f973c7dec49"></a>

### `ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT`

Значение `8` · Перечисление `AccelerationStructureFlagBits` · Битовая маска `true`

При построении структуры ускорения приоритет отдается производительности сборки, а не производительности обхода лучей.

**experimental** 

<a id="entry-0807f44c6e2f02"></a>

### `ACCELERATION_STRUCTURE_LOW_MEMORY_BIT`

Значение `16` · Перечисление `AccelerationStructureFlagBits` · Битовая маска `true`

Уменьшает объем памяти, используемой структурой ускорения, что потенциально может привести к снижению производительности обхода лучей.

**experimental** 

<a id="entry-6c386de56f5648"></a>

### `ACCELERATION_STRUCTURE_GEOMETRY_OPAQUE_BIT`

Значение `1` · Перечисление `AccelerationStructureGeometryFlagBits` · Битовая маска `true`

Непрозрачная геометрия не вызывает шейдеры, отвечающие за срабатывание.

**experimental** 

<a id="entry-516d1f0f880f5b"></a>

### `ACCELERATION_STRUCTURE_GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT`

Значение `2` · Перечисление `AccelerationStructureGeometryFlagBits` · Битовая маска `true`

Данная геометрия вызывает шейдер для каждого попадания только один раз для каждого примитива.

**experimental** 

<a id="entry-75fa1cfd8edc83"></a>

### `ACCELERATION_STRUCTURE_INSTANCE_TRIANGLE_FACING_CULL_DISABLE_BIT`

Значение `1` · Перечисление `AccelerationStructureInstanceFlagBits` · Битовая маска `true`

Отключает отсечение треугольных граней для данного экземпляра во время обхода луча.

**experimental** 

<a id="entry-809250b592145b"></a>

### `ACCELERATION_STRUCTURE_INSTANCE_TRIANGLE_FLIP_FACING_BIT`

Значение `2` · Перечисление `AccelerationStructureInstanceFlagBits` · Битовая маска `true`

В данном случае при обходе луча изменяет направление треугольника на противоположное.

**experimental** 

<a id="entry-f4f4be1311ba36"></a>

### `ACCELERATION_STRUCTURE_INSTANCE_FORCE_OPAQUE_BIT`

Значение `4` · Перечисление `AccelerationStructureInstanceFlagBits` · Битовая маска `true`

В данном случае эта функция заставляет все геометрические объекты рассматриваться как непрозрачные, предотвращая вызов любых шейдеров попадания.

**experimental** 

<a id="entry-8cd40ae842d418"></a>

### `ACCELERATION_STRUCTURE_INSTANCE_FORCE_NO_OPAQUE_BIT`

Значение `8` · Перечисление `AccelerationStructureInstanceFlagBits` · Битовая маска `true`

В данном случае эта функция заставляет все геометрические объекты рассматриваться как непрозрачные, что позволяет вызывать любые шейдеры попадания.

**experimental** 

<a id="entry-1b57cb4ecbe82b"></a>

### `UNIFORM_TYPE_SAMPLER`

Значение `0` · Перечисление `UniformType`

Образец униформы.

<a id="entry-eb448b328a6c3f"></a>

### `UNIFORM_TYPE_SAMPLER_WITH_TEXTURE`

Значение `1` · Перечисление `UniformType`

Образец униформы с текстурой.

<a id="entry-6161e63a328ee1"></a>

### `UNIFORM_TYPE_TEXTURE`

Значение `2` · Перечисление `UniformType`

Текстура однородная.

<a id="entry-f74c5df4bc884c"></a>

### `UNIFORM_TYPE_IMAGE`

Значение `3` · Перечисление `UniformType`

Изображение однородное.

<a id="entry-99136097393429"></a>

### `UNIFORM_TYPE_TEXTURE_BUFFER`

Значение `4` · Перечисление `UniformType`

Текстурный буфер равномерный.

<a id="entry-0e9c85f02e13d2"></a>

### `UNIFORM_TYPE_SAMPLER_WITH_TEXTURE_BUFFER`

Значение `5` · Перечисление `UniformType`

Униформа сэмплера с текстурным буфером.

<a id="entry-83197e7b586a74"></a>

### `UNIFORM_TYPE_IMAGE_BUFFER`

Значение `6` · Перечисление `UniformType`

Буфер изображения равномерный.

<a id="entry-34fbbe1c46a755"></a>

### `UNIFORM_TYPE_UNIFORM_BUFFER`

Значение `7` · Перечисление `UniformType`

Унифицированная буферная униформа.

<a id="entry-3dcaecea1f98bc"></a>

### `UNIFORM_TYPE_STORAGE_BUFFER`

Значение `8` · Перечисление `UniformType`

[Буфер хранения](https://vkguide.dev/docs/chapter-4/storage_buffers/) униформа.

<a id="entry-801636943c513e"></a>

### `UNIFORM_TYPE_INPUT_ATTACHMENT`

Значение `9` · Перечисление `UniformType`

вставка для ввода униформы.

<a id="entry-12fa700895b084"></a>

### `UNIFORM_TYPE_UNIFORM_BUFFER_DYNAMIC`

Значение `10` · Перечисление `UniformType`

Аналогично UNIFORM_TYPE_UNIFORM_BUFFER, но для буферов, созданных с помощью BUFFER_CREATION_DYNAMIC_PERSISTENT_BIT.
**Примечание:** Этот флаг недоступен пользователям GD из-за его чрезмерной опасности (т.е. неправильное использование может привести к визуальным сбоям).
Он доступен в случае, если пользователи GD получают от Godot буфер, созданный с таким флагом.

<a id="entry-0e40006480e204"></a>

### `UNIFORM_TYPE_STORAGE_BUFFER_DYNAMIC`

Значение `11` · Перечисление `UniformType`

Аналогично UNIFORM_TYPE_STORAGE_BUFFER, но для буферов, созданных с помощью BUFFER_CREATION_DYNAMIC_PERSISTENT_BIT.
**Примечание:** Этот флаг недоступен пользователям GD из-за его чрезмерной опасности (т.е. неправильное использование может привести к визуальным сбоям).
Он отображается в случае, если пользователи GD получают от Godot буфер, созданный с таким флагом.

<a id="entry-913c014730b337"></a>

### `UNIFORM_TYPE_ACCELERATION_STRUCTURE`

Значение `12` · Перечисление `UniformType`

Униформа структуры ускорения.

<a id="entry-53374845071571"></a>

### `UNIFORM_TYPE_MAX`

Значение `13` · Перечисление `UniformType`

Представляет размер перечисления `UniformType`.

<a id="entry-3bade23b374443"></a>

### `RENDER_PRIMITIVE_POINTS`

Значение `0` · Перечисление `RenderPrimitive`

Примитив рендеринга точки (с постоянным размером, независимо от расстояния до камеры).

<a id="entry-721faa99b83a82"></a>

### `RENDER_PRIMITIVE_LINES`

Значение `1` · Перечисление `RenderPrimitive`

Примитив рендеринга списка линий. Линии рисуются отдельно друг от друга.

<a id="entry-8dd0934317677f"></a>

### `RENDER_PRIMITIVE_LINES_WITH_ADJACENCY`

Значение `2` · Перечисление `RenderPrimitive`

[Примитив рендеринга списка линий с соседством.](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#drawing-line-lists-with-adjacency)
**Примечание:** Смежность полезна только с геометрическими шейдерами, которые Godot не раскрывает.

<a id="entry-c3800fcd42ae72"></a>

### `RENDER_PRIMITIVE_LINESTRIPS`

Значение `3` · Перечисление `RenderPrimitive`

Примитив рендеринга полосовой линии. Нарисованные линии соединяются с предыдущей вершиной.

<a id="entry-3e928821fbdfd4"></a>

### `RENDER_PRIMITIVE_LINESTRIPS_WITH_ADJACENCY`

Значение `4` · Перечисление `RenderPrimitive`

[Примитив рендеринга полос линий с соседством.](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#drawing-line-strips-with-adjacency)
**Примечание:** Смежность полезна только с геометрическими шейдерами, которые Godot не раскрывает.

<a id="entry-e23c6b45999839"></a>

### `RENDER_PRIMITIVE_TRIANGLES`

Значение `5` · Перечисление `RenderPrimitive`

Примитив рендеринга списка треугольников. Треугольники рисуются отдельно друг от друга.

<a id="entry-6ae7b616c39ac5"></a>

### `RENDER_PRIMITIVE_TRIANGLES_WITH_ADJACENCY`

Значение `6` · Перечисление `RenderPrimitive`

[Примитив рендеринга списка треугольников с соседством.](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#drawing-triangle-lists-with-adjacency)
**Примечание:** Смежность полезна только с геометрическими шейдерами, которые Godot не раскрывает.

<a id="entry-200d368c88bf15"></a>

### `RENDER_PRIMITIVE_TRIANGLE_STRIPS`

Значение `7` · Перечисление `RenderPrimitive`

Примитив рендеринга полосы треугольника. Нарисованные треугольники соединяются с предыдущим треугольником.

<a id="entry-e8cea5ccea31e6"></a>

### `RENDER_PRIMITIVE_TRIANGLE_STRIPS_WITH_AJACENCY`

Значение `8` · Перечисление `RenderPrimitive`

[Примитив рендеринга полоски треугольника с соседством.](https://registry.khronos.org/vulkan/specs/1.3-extensions/html/vkspec.html#drawing-triangle-strips-with-adjacency)
**Примечание:** Смежность полезна только с геометрическими шейдерами, которые Godot не раскрывает.

<a id="entry-5bc2fca55ad677"></a>

### `RENDER_PRIMITIVE_TRIANGLE_STRIPS_WITH_RESTART_INDEX`

Значение `9` · Перечисление `RenderPrimitive`

Примитив рендеринга полосы треугольников с включенным *перезапуском примитива*. Нарисованные треугольники связаны с предыдущим треугольником, но индекс перезапуска примитива может быть указан перед рисованием, чтобы создать вторую полосу треугольников после указанного индекса.
**Примечание:** Совместимо только с индексированными рисунками.

<a id="entry-ff9ce8ff32ba5a"></a>

### `RENDER_PRIMITIVE_TESSELATION_PATCH`

Значение `10` · Перечисление `RenderPrimitive`

Примитив рендеринга патчей тесселяции. Полезно только с шейдерами тесселяции, которые можно использовать для деформации этих патчей.

<a id="entry-22cf9e81fded8b"></a>

### `RENDER_PRIMITIVE_MAX`

Значение `11` · Перечисление `RenderPrimitive`

Представляет размер перечисления `RenderPrimitive`.

<a id="entry-ba6fc4ce4aa376"></a>

### `POLYGON_CULL_DISABLED`

Значение `0` · Перечисление `PolygonCullMode`

Не используйте отбраковку передней или задней поверхности полигона.

<a id="entry-2ab72324d1acb6"></a>

### `POLYGON_CULL_FRONT`

Значение `1` · Перечисление `PolygonCullMode`

Использовать отсечение фронтальных граней полигонов (грани, направленные в сторону камеры, скрыты).

<a id="entry-c9f205f4bb186b"></a>

### `POLYGON_CULL_BACK`

Значение `2` · Перечисление `PolygonCullMode`

Использовать отсечение обратных граней полигонов (грани, направленные в сторону от камеры, скрыты).

<a id="entry-288e782cb00a05"></a>

### `POLYGON_FRONT_FACE_CLOCKWISE`

Значение `0` · Перечисление `PolygonFrontFace`

Порядок поворота по часовой стрелке позволяет определить, какая грань многоугольника является его передней гранью.

<a id="entry-174e556a69552d"></a>

### `POLYGON_FRONT_FACE_COUNTER_CLOCKWISE`

Значение `1` · Перечисление `PolygonFrontFace`

Порядок вращения против часовой стрелки для определения того, какая грань многоугольника является его передней гранью.

<a id="entry-8ce0f15a627c31"></a>

### `STENCIL_OP_KEEP`

Значение `0` · Перечисление `StencilOperation`

Сохранить текущее значение трафарета.

<a id="entry-33252500ea780f"></a>

### `STENCIL_OP_ZERO`

Значение `1` · Перечисление `StencilOperation`

Установите значение трафарета на `0`.

<a id="entry-114a65e4259296"></a>

### `STENCIL_OP_REPLACE`

Значение `2` · Перечисление `StencilOperation`

Замените существующее значение трафарета новым.

<a id="entry-213328dfaef350"></a>

### `STENCIL_OP_INCREMENT_AND_CLAMP`

Значение `3` · Перечисление `StencilOperation`

Увеличить существующее значение трафарета и зафиксировать его на максимально представимом беззнаковом значении, если оно достигнуто. Биты трафарета рассматриваются как беззнаковое целое число.

<a id="entry-62674b83fd1f3d"></a>

### `STENCIL_OP_DECREMENT_AND_CLAMP`

Значение `4` · Перечисление `StencilOperation`

Уменьшить существующее значение трафарета и зафиксировать его на минимальном значении, если оно достигнуто. Биты трафарета рассматриваются как беззнаковое целое число.

<a id="entry-d3b21bcdd605c1"></a>

### `STENCIL_OP_INVERT`

Значение `5` · Перечисление `StencilOperation`

Побитовое инвертирование существующего значения трафарета.

<a id="entry-8a8d35fcd6c465"></a>

### `STENCIL_OP_INCREMENT_AND_WRAP`

Значение `6` · Перечисление `StencilOperation`

Увеличить значение трафарета и перейти к `0` при достижении максимального представимого беззнакового значения. Биты трафарета рассматриваются как беззнаковое целое число.

<a id="entry-19fa8cd2e7faa7"></a>

### `STENCIL_OP_DECREMENT_AND_WRAP`

Значение `7` · Перечисление `StencilOperation`

Уменьшить значение трафарета и вернуться к максимально представимому беззнаковому значению, если достигнуто минимум. Биты трафарета рассматриваются как беззнаковое целое число.

<a id="entry-e0143069e0a7fc"></a>

### `STENCIL_OP_MAX`

Значение `8` · Перечисление `StencilOperation`

Представляет размер перечисления `StencilOperation`.

<a id="entry-bf4d1a60ea961e"></a>

### `COMPARE_OP_NEVER`

Значение `0` · Перечисление `CompareOperator`

Сравнение «Никогда» (противоположно `COMPARE_OP_ALWAYS`).

<a id="entry-8d945dceffc1ea"></a>

### `COMPARE_OP_LESS`

Значение `1` · Перечисление `CompareOperator`

Сравнение "меньше, чем".

<a id="entry-facf42717388dc"></a>

### `COMPARE_OP_EQUAL`

Значение `2` · Перечисление `CompareOperator`

"Равноценное" сравнение.

<a id="entry-8e87f2da7dbc32"></a>

### `COMPARE_OP_LESS_OR_EQUAL`

Значение `3` · Перечисление `CompareOperator`

Сравнение "меньше или равно".

<a id="entry-68ed0978106c65"></a>

### `COMPARE_OP_GREATER`

Значение `4` · Перечисление `CompareOperator`

Сравнение "больше, чем".

<a id="entry-5cc8f974e6c036"></a>

### `COMPARE_OP_NOT_EQUAL`

Значение `5` · Перечисление `CompareOperator`

Сравнение "Не равно".

<a id="entry-028c637f5c5004"></a>

### `COMPARE_OP_GREATER_OR_EQUAL`

Значение `6` · Перечисление `CompareOperator`

Сравнение «больше или равно».

<a id="entry-ab40a7ce3177c4"></a>

### `COMPARE_OP_ALWAYS`

Значение `7` · Перечисление `CompareOperator`

Сравнение «Всегда» (противоположно `COMPARE_OP_NEVER`).

<a id="entry-05aeb8c7eeb034"></a>

### `COMPARE_OP_MAX`

Значение `8` · Перечисление `CompareOperator`

Представляет размер перечисления `CompareOperator`.

<a id="entry-75e1ea8c0f9238"></a>

### `LOGIC_OP_CLEAR`

Значение `0` · Перечисление `LogicOperation`

Очистить логическую операцию (результат всегда `0`). См. также `LOGIC_OP_SET`.

<a id="entry-a31fb6a0993b6e"></a>

### `LOGIC_OP_AND`

Значение `1` · Перечисление `LogicOperation`

Логическая операция И.

<a id="entry-9fe6b2f71c79de"></a>

### `LOGIC_OP_AND_REVERSE`

Значение `2` · Перечисление `LogicOperation`

Логическая операция И с инвертируемым операндом *destination* (назначение). См. также `LOGIC_OP_AND_INVERTED`.

<a id="entry-1eb5fdd0bb9184"></a>

### `LOGIC_OP_COPY`

Значение `3` · Перечисление `LogicOperation`

Операция копирования логики (сохраняет значение *source* (источник) как есть). См. также `LOGIC_OP_COPY_INVERTED` и `LOGIC_OP_NO_OP`.

<a id="entry-c602d4be1b8a97"></a>

### `LOGIC_OP_AND_INVERTED`

Значение `4` · Перечисление `LogicOperation`

Логическая операция И с инвертируемым операндом *source*. См. также `LOGIC_OP_AND_REVERSE`.

<a id="entry-20cf12d0737e81"></a>

### `LOGIC_OP_NO_OP`

Значение `5` · Перечисление `LogicOperation`

Логическая операция без операции (сохраняет значение *destination* как есть). См. также `LOGIC_OP_COPY`.

<a id="entry-d75356c3abfa44"></a>

### `LOGIC_OP_XOR`

Значение `6` · Перечисление `LogicOperation`

Логическая операция «исключающее ИЛИ» (XOR).

<a id="entry-6880486a939171"></a>

### `LOGIC_OP_OR`

Значение `7` · Перечисление `LogicOperation`

Логическая операция ИЛИ.

<a id="entry-94f29acef87251"></a>

### `LOGIC_OP_NOR`

Значение `8` · Перечисление `LogicOperation`

Логическая операция «НЕ-ИЛИ» (NOR).

<a id="entry-ef1b095a9e2e1d"></a>

### `LOGIC_OP_EQUIVALENT`

Значение `9` · Перечисление `LogicOperation`

Логическая операция «не-исключающее ИЛИ» (XNOR).

<a id="entry-b4e13adc07e5d0"></a>

### `LOGIC_OP_INVERT`

Значение `10` · Перечисление `LogicOperation`

Инвертировать логическую операцию.

<a id="entry-d4f374992105a0"></a>

### `LOGIC_OP_OR_REVERSE`

Значение `11` · Перечисление `LogicOperation`

Логическая операция ИЛИ с инвертируемым операндом *destination*. См. также `LOGIC_OP_OR_REVERSE`.

<a id="entry-afd82fb9ff2696"></a>

### `LOGIC_OP_COPY_INVERTED`

Значение `12` · Перечисление `LogicOperation`

Логическая операция НЕ (инвертирует значение). См. также `LOGIC_OP_COPY`.

<a id="entry-5e349a8d16870f"></a>

### `LOGIC_OP_OR_INVERTED`

Значение `13` · Перечисление `LogicOperation`

Логическая операция ИЛИ с инвертируемым операндом *source*. См. также `LOGIC_OP_OR_REVERSE`.

<a id="entry-a0ad4fea0eb011"></a>

### `LOGIC_OP_NAND`

Значение `14` · Перечисление `LogicOperation`

Логическая операция НЕ-И (NAND).

<a id="entry-c592e1068a12e4"></a>

### `LOGIC_OP_SET`

Значение `15` · Перечисление `LogicOperation`

Логическая операция SET (результат всегда `1`). См. также `LOGIC_OP_CLEAR`.

<a id="entry-dc84441ee33a66"></a>

### `LOGIC_OP_MAX`

Значение `16` · Перечисление `LogicOperation`

Представляет размер перечисления `LogicOperation`.

<a id="entry-e4215b76882063"></a>

### `BLEND_FACTOR_ZERO`

Значение `0` · Перечисление `BlendFactor`

Постоянный коэффициент смешивания `0,0`.

<a id="entry-9c091f3482faea"></a>

### `BLEND_FACTOR_ONE`

Значение `1` · Перечисление `BlendFactor`

Постоянный коэффициент смешивания `1.0`.

<a id="entry-005fa55303f5da"></a>

### `BLEND_FACTOR_SRC_COLOR`

Значение `2` · Перечисление `BlendFactor`

Коэффициент смешивания цветов — это `source color`. Фактор альфа-смешивания — это `source alpha`.

<a id="entry-2bb5d3b535f39f"></a>

### `BLEND_FACTOR_ONE_MINUS_SRC_COLOR`

Значение `3` · Перечисление `BlendFactor`

Коэффициент смешивания цветов составляет `1,0 - source color`. Коэффициент смешивания альфа составляет `1,0 - source alpha`.

<a id="entry-fa32ee78d26ea6"></a>

### `BLEND_FACTOR_DST_COLOR`

Значение `4` · Перечисление `BlendFactor`

Коэффициент смешивания цветов — `destination color`. Коэффициент смешивания альфа — `destination alpha`.

<a id="entry-faded44b09b4b3"></a>

### `BLEND_FACTOR_ONE_MINUS_DST_COLOR`

Значение `5` · Перечисление `BlendFactor`

Коэффициент смешивания цветов составляет`1.0 - destination color`. Коэффициент смешивания альфа составляет `1.0 - destination alpha`.

<a id="entry-252eb69cd7e2a3"></a>

### `BLEND_FACTOR_SRC_ALPHA`

Значение `6` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала — `source alpha`.

<a id="entry-54ad56fc2ef163"></a>

### `BLEND_FACTOR_ONE_MINUS_SRC_ALPHA`

Значение `7` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала составляет `1.0 - source alpha`.

<a id="entry-5821fd9fc26105"></a>

### `BLEND_FACTOR_DST_ALPHA`

Значение `8` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала — `destination alpha`.

<a id="entry-3cb579caa07cda"></a>

### `BLEND_FACTOR_ONE_MINUS_DST_ALPHA`

Значение `9` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала составляет `1.0 - destination alpha`.

<a id="entry-471a9934ac5eed"></a>

### `BLEND_FACTOR_CONSTANT_COLOR`

Значение `10` · Перечисление `BlendFactor`

Фактор смешивания цветов — `blend constant color`.. Фактор смешивания альфа —`blend constant alpha` (см. `draw_list_set_blend_constants`).

<a id="entry-1d474b908e6454"></a>

### `BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR`

Значение `11` · Перечисление `BlendFactor`

Коэффициент смешивания цветов равен `1.0 - blend constant color`. Коэффициент смешивания альфа равен `1.0 - blend constant alpha` (см. `draw_list_set_blend_constants`).

<a id="entry-4621ddac679941"></a>

### `BLEND_FACTOR_CONSTANT_ALPHA`

Значение `12` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала — `blend constant alpha` (см. `draw_list_set_blend_constants`).

<a id="entry-da92487f2f004b"></a>

### `BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA`

Значение `13` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала равен `1.0 - blend constant alpha` (см. `draw_list_set_blend_constants`).

<a id="entry-7fb9bb8cd0bfad"></a>

### `BLEND_FACTOR_SRC_ALPHA_SATURATE`

Значение `14` · Перечисление `BlendFactor`

Коэффициент смешивания цветов равен `min(source alpha, 1.0 - destination alpha)`. Коэффициент смешивания альфа равен `1.0`.

<a id="entry-e3fe19d2b7d74b"></a>

### `BLEND_FACTOR_SRC1_COLOR`

Значение `15` · Перечисление `BlendFactor`

Фактор смешивания цветов — `second source color`. Фактор смешивания альфа — `second source alpha`. Актуально только для смешивания двух источников.

<a id="entry-43727b2fc1fc78"></a>

### `BLEND_FACTOR_ONE_MINUS_SRC1_COLOR`

Значение `16` · Перечисление `BlendFactor`

Коэффициент смешивания цветов равен `1.0 - second source color`. Коэффициент смешивания альфа равен `1.0 - second source alpha`. Актуально только для смешивания двух источников.

<a id="entry-23df7747900191"></a>

### `BLEND_FACTOR_SRC1_ALPHA`

Значение `17` · Перечисление `BlendFactor`

Фактор смешивания цвета и альфа-канала — `second source alpha`. Актуально только для смешивания двух источников.

<a id="entry-e0ea99c374c73e"></a>

### `BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA`

Значение `18` · Перечисление `BlendFactor`

Коэффициент смешивания цвета и альфа-канала составляет `1.0 - second source alpha`. Актуально только для смешивания двух источников.

<a id="entry-9f164cbad19197"></a>

### `BLEND_FACTOR_MAX`

Значение `19` · Перечисление `BlendFactor`

Представляет размер перечисления `BlendFactor`.

<a id="entry-44b7c6cf4bf34d"></a>

### `BLEND_OP_ADD`

Значение `0` · Перечисление `BlendOperation`

Операция аддитивного смешивания (`source + destination`).

<a id="entry-eda16fe4ca28dc"></a>

### `BLEND_OP_SUBTRACT`

Значение `1` · Перечисление `BlendOperation`

Операция субтрактивного смешивания (`source - destination`).

<a id="entry-78738a4c135f87"></a>

### `BLEND_OP_REVERSE_SUBTRACT`

Значение `2` · Перечисление `BlendOperation`

Операция обратного вычитающего смешивания(`destination - source`).

<a id="entry-be20aab2a3f23b"></a>

### `BLEND_OP_MINIMUM`

Значение `3` · Перечисление `BlendOperation`

Минимальная операция смешивания (сохранить наименьшее значение из двух).

<a id="entry-56483fa246476d"></a>

### `BLEND_OP_MAXIMUM`

Значение `4` · Перечисление `BlendOperation`

Максимальное смешивание (сохранить наибольшее значение из двух).

<a id="entry-6fe6bd00c679b8"></a>

### `BLEND_OP_MAX`

Значение `5` · Перечисление `BlendOperation`

Представляет размер перечисления `BlendOperation`.

<a id="entry-f95b2eea85fd3c"></a>

### `DYNAMIC_STATE_LINE_WIDTH`

Значение `1` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Позволяет динамически изменять ширину линий рендеринга.

<a id="entry-2008749ff860fd"></a>

### `DYNAMIC_STATE_DEPTH_BIAS`

Значение `2` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Позволяет динамически изменять смещение глубины.

<a id="entry-54ea0f985740df"></a>

### `DYNAMIC_STATE_BLEND_CONSTANTS`

Значение `4` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Разрешает динамическое задание параметра BLEND_CONSTANTS для графического конвейера.

<a id="entry-ee2feda400a2a3"></a>

### `DYNAMIC_STATE_DEPTH_BOUNDS`

Значение `8` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Разрешает динамическое задание параметра DEPTH_BOUNDS для графического конвейера.

<a id="entry-dd406ea50aac20"></a>

### `DYNAMIC_STATE_STENCIL_COMPARE_MASK`

Значение `16` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Разрешает динамическое задание параметра STENCIL_COMPARE_MASK для графического конвейера.

<a id="entry-d8f87334cb62b9"></a>

### `DYNAMIC_STATE_STENCIL_WRITE_MASK`

Значение `32` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Разрешает динамическое задание параметра STENCIL_WRITE_MASK для графического конвейера.

<a id="entry-09d91d8e29d16f"></a>

### `DYNAMIC_STATE_STENCIL_REFERENCE`

Значение `64` · Перечисление `PipelineDynamicStateFlags` · Битовая маска `true`

Разрешает динамическое задание параметра STENCIL_REFERENCE для графического конвейера.

<a id="entry-3799aa4c6c6795"></a>

### `INITIAL_ACTION_LOAD`

Значение `0` · Перечисление `InitialAction`

Загрузите предыдущее содержимое буфера кадра.

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-6dad9ee30a3d0b"></a>

### `INITIAL_ACTION_CLEAR`

Значение `1` · Перечисление `InitialAction`

Очистить весь буфер кадра или его указанную область.

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-33dbf9adb93e56"></a>

### `INITIAL_ACTION_DISCARD`

Значение `2` · Перечисление `InitialAction`

Игнорировать предыдущее содержимое буфера кадра. Это самый быстрый вариант, если вы перезапишете все пиксели и вам не нужно их считывать.

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-bd29f989af7e0c"></a>

### `INITIAL_ACTION_MAX`

Значение `3` · Перечисление `InitialAction`

Представляет размер перечисления `InitialAction`.

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-2358e055ff41fa"></a>

### `INITIAL_ACTION_CLEAR_REGION`

Значение `1` · Перечисление `InitialAction`

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-661c4e6e09b51c"></a>

### `INITIAL_ACTION_CLEAR_REGION_CONTINUE`

Значение `1` · Перечисление `InitialAction`

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-142819a744b250"></a>

### `INITIAL_ACTION_KEEP`

Значение `0` · Перечисление `InitialAction`

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-cff64f647d064d"></a>

### `INITIAL_ACTION_DROP`

Значение `2` · Перечисление `InitialAction`

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-a17ca18f192590"></a>

### `INITIAL_ACTION_CONTINUE`

Значение `0` · Перечисление `InitialAction`

**deprecated** Первоначальные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-7681aac584f4f0"></a>

### `FINAL_ACTION_STORE`

Значение `0` · Перечисление `FinalAction`

Сохраните результат списка отрисовки в буфере кадра. Это то, что вы обычно хотите сделать.

**deprecated** Окончательные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-17520a1a46e740"></a>

### `FINAL_ACTION_DISCARD`

Значение `1` · Перечисление `FinalAction`

Отменить содержимое буфера кадра. Это самый быстрый вариант, если вам не нужно использовать результаты списка розыгрыша.

**deprecated** Окончательные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-cd6ac6f08478fb"></a>

### `FINAL_ACTION_MAX`

Значение `2` · Перечисление `FinalAction`

Представляет размер перечисления `FinalAction`.

**deprecated** Окончательные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-22e692d036c9c2"></a>

### `FINAL_ACTION_READ`

Значение `0` · Перечисление `FinalAction`

**deprecated** Окончательные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-18b16d216f577e"></a>

### `FINAL_ACTION_CONTINUE`

Значение `0` · Перечисление `FinalAction`

**deprecated** Окончательные действия выполняются автоматически с помощью RenderingDevice.

<a id="entry-9ec28f66a4d9b8"></a>

### `SHADER_STAGE_VERTEX`

Значение `0` · Перечисление `ShaderStage`

Стадия вершинного шейдера. Это можно использовать для манипулирования вершинами из шейдера (но не для создания новых вершин).

<a id="entry-c5a61dcf2c79a8"></a>

### `SHADER_STAGE_FRAGMENT`

Значение `1` · Перечисление `ShaderStage`

Этап фрагментного шейдера (называемый «пиксельным шейдером» в Direct3D). Его можно использовать для манипулирования пикселями из шейдера.

<a id="entry-95b88366ac0d19"></a>

### `SHADER_STAGE_TESSELATION_CONTROL`

Значение `2` · Перечисление `ShaderStage`

Этап шейдера управления тесселяцией. Это можно использовать для создания дополнительной геометрии из шейдера.

<a id="entry-a12b5421437186"></a>

### `SHADER_STAGE_TESSELATION_EVALUATION`

Значение `3` · Перечисление `ShaderStage`

Этап шейдера оценки тесселяции. Это можно использовать для создания дополнительной геометрии из шейдера.

<a id="entry-a181f190bec057"></a>

### `SHADER_STAGE_COMPUTE`

Значение `4` · Перечисление `ShaderStage`

Этап вычислительного шейдера. Это может быть использовано для запуска произвольных вычислительных задач в шейдере, выполняя их на GPU вместо CPU.

<a id="entry-87a7b3b16fc582"></a>

### `SHADER_STAGE_RAYGEN`

Значение `5` · Перечисление `ShaderStage`

Этап генерации лучей в шейдере. Его можно использовать для генерации первичных лучей.

<a id="entry-e94cf30b3954e1"></a>

### `SHADER_STAGE_ANY_HIT`

Значение `6` · Перечисление `ShaderStage`

Любой этап шейдера попадания. Вызывается, когда точки пересечения лучей не являются непрозрачными. Это можно использовать для указания того, что происходит, когда луч попадает в любую из геометрических фигур в сцене.

<a id="entry-b91ebd1f525bdc"></a>

### `SHADER_STAGE_CLOSEST_HIT`

Значение `7` · Перечисление `ShaderStage`

Этап шейдера "Ближайшее попадание". Он позволяет задать, что происходит, когда луч попадает в ближайшую геометрическую фигуру в сцене.

<a id="entry-af8c74bbc55e38"></a>

### `SHADER_STAGE_MISS`

Значение `8` · Перечисление `ShaderStage`

Этап промаха шейдера. Это позволяет указать, что произойдет, если луч не попадет ни во что в сцене.

<a id="entry-58de4e2f8f786c"></a>

### `SHADER_STAGE_INTERSECTION`

Значение `9` · Перечисление `ShaderStage`

Этап шейдера пересечения. Шейдер пересечения для треугольников встроен. Его можно использовать для вычисления пересечений лучей с примитивами, которые не являются треугольниками.

<a id="entry-243f26ecd0d24b"></a>

### `SHADER_STAGE_MAX`

Значение `10` · Перечисление `ShaderStage`

Представляет размер перечисления `ShaderStage`.

<a id="entry-441bbb0687aa93"></a>

### `SHADER_STAGE_VERTEX_BIT`

Значение `1` · Перечисление `ShaderStage`

Бит этапа вершинного шейдера (см. также `SHADER_STAGE_VERTEX`).

<a id="entry-5e3b142991342d"></a>

### `SHADER_STAGE_FRAGMENT_BIT`

Значение `2` · Перечисление `ShaderStage`

Бит этапа фрагментного шейдера (см. также `SHADER_STAGE_FRAGMENT`).

<a id="entry-2fb4b71713e572"></a>

### `SHADER_STAGE_TESSELATION_CONTROL_BIT`

Значение `4` · Перечисление `ShaderStage`

Бит этапа шейдера управления тесселяцией (см. также `SHADER_STAGE_TESSELATION_CONTROL`).

<a id="entry-4c5403f2fd4718"></a>

### `SHADER_STAGE_TESSELATION_EVALUATION_BIT`

Значение `8` · Перечисление `ShaderStage`

Бит этапа шейдера оценки тесселяции (см. также `SHADER_STAGE_TESSELATION_EVALUATION`).

<a id="entry-87908d9bc21ea9"></a>

### `SHADER_STAGE_COMPUTE_BIT`

Значение `16` · Перечисление `ShaderStage`

Вычислить бит этапа шейдера (см. также `SHADER_STAGE_COMPUTE`).

<a id="entry-6320ebc71a0004"></a>

### `SHADER_STAGE_RAYGEN_BIT`

Значение `32` · Перечисление `ShaderStage`

Бит этапа генерации шейдера лучей (см. также `SHADER_STAGE_RAYGEN`).

<a id="entry-46cede68eac221"></a>

### `SHADER_STAGE_ANY_HIT_BIT`

Значение `64` · Перечисление `ShaderStage`

Любой бит этапа шейдера попадания (см. также `SHADER_STAGE_ANY_HIT`).

<a id="entry-77fe7bf70bb081"></a>

### `SHADER_STAGE_CLOSEST_HIT_BIT`

Значение `128` · Перечисление `ShaderStage`

Бит этапа шейдера ближайшего попадания (см. также `SHADER_STAGE_CLOSEST_HIT`).

<a id="entry-ce32e1afc32560"></a>

### `SHADER_STAGE_MISS_BIT`

Значение `256` · Перечисление `ShaderStage`

Пропущенный бит этапа шейдера (см. также `SHADER_STAGE_MISS`).

<a id="entry-761ded2d480931"></a>

### `SHADER_STAGE_INTERSECTION_BIT`

Значение `512` · Перечисление `ShaderStage`

Бит этапа шейдера пересечения (см. также `SHADER_STAGE_INTERSECTION`).

<a id="entry-3a1a0e334c7c6e"></a>

### `SHADER_LANGUAGE_GLSL`

Значение `0` · Перечисление `ShaderLanguage`

Язык шейдеров Khronos GLSL (используется изначально OpenGL и Vulkan). Это язык, используемый для основных шейдеров Godot.

<a id="entry-6322eec96d6dae"></a>

### `SHADER_LANGUAGE_HLSL`

Значение `1` · Перечисление `ShaderLanguage`

Язык шейдеров высокого уровня от Microsoft (используется изначально в Direct3D, но может также использоваться в Vulkan).

<a id="entry-7499853ed4798e"></a>

### `PIPELINE_SPECIALIZATION_CONSTANT_TYPE_BOOL`

Значение `0` · Перечисление `PipelineSpecializationConstantType`

Константа логической специализации.

<a id="entry-073d78351336d7"></a>

### `PIPELINE_SPECIALIZATION_CONSTANT_TYPE_INT`

Значение `1` · Перечисление `PipelineSpecializationConstantType`

Целочисленная константа специализации.

<a id="entry-d73fd4da1f7c78"></a>

### `PIPELINE_SPECIALIZATION_CONSTANT_TYPE_FLOAT`

Значение `2` · Перечисление `PipelineSpecializationConstantType`

Константа специализации с плавающей точкой.

<a id="entry-37ab268e847c7f"></a>

### `SUPPORTS_METALFX_SPATIAL`

Значение `3` · Перечисление `Features`

Поддержка пространственного (spatial) увеличения разрешения MetalFX.

<a id="entry-fab99ae28709a6"></a>

### `SUPPORTS_METALFX_TEMPORAL`

Значение `4` · Перечисление `Features`

Поддержка MetalFX temporal upscaling.

<a id="entry-d43bbafddcad8c"></a>

### `SUPPORTS_BUFFER_DEVICE_ADDRESS`

Значение `6` · Перечисление `Features`

Поддерживает расширение адреса буферного устройства.

<a id="entry-9642802e30ed37"></a>

### `SUPPORTS_IMAGE_ATOMIC_32_BIT`

Значение `7` · Перечисление `Features`

Поддержка 32-разрядных атомных операций изображения.

<a id="entry-b54219f30fbc82"></a>

### `SUPPORTS_RAY_QUERY`

Значение `11` · Перечисление `Features`

Поддержка расширения для запросов лучей.

**Примечание:** В настоящее время это поддерживается только при использовании Vulkan. На macOS и iOS (даже на оборудовании, поддерживающем трассировку лучей) это не поддерживается из-за ограничений MoltenVK.

<a id="entry-2e6babdf1e1070"></a>

### `SUPPORTS_RAYTRACING_PIPELINE`

Значение `12` · Перечисление `Features`

Поддержка расширения конвейера трассировки лучей.

**Примечание:** В настоящее время это поддерживается только при использовании Vulkan. На macOS и iOS (даже на оборудовании, поддерживающем трассировку лучей) это не поддерживается из-за ограничений MoltenVK.

<a id="entry-ac05a6ee0824dc"></a>

### `SUPPORTS_HDR_OUTPUT`

Значение `13` · Перечисление `Features`

Поддержка вывода изображения с расширенным динамическим диапазоном (HDR).

<a id="entry-4f3314cb631bec"></a>

### `LIMIT_MAX_BOUND_UNIFORM_SETS`

Значение `0` · Перечисление `Limit`

Максимальное количество комплектов униформы, которые можно связать одновременно.

<a id="entry-704e593728fc47"></a>

### `LIMIT_MAX_FRAMEBUFFER_COLOR_ATTACHMENTS`

Значение `1` · Перечисление `Limit`

Максимальное количество подключений цветного кадрового буфера, которые можно использовать одновременно.

<a id="entry-47a41dbc94e1b6"></a>

### `LIMIT_MAX_TEXTURES_PER_UNIFORM_SET`

Значение `2` · Перечисление `Limit`

Максимальное количество текстур, которые можно использовать в одном наборе униформы.

<a id="entry-90b49c412ea7f8"></a>

### `LIMIT_MAX_SAMPLERS_PER_UNIFORM_SET`

Значение `3` · Перечисление `Limit`

Максимальное количество пробоотборников, которые можно использовать в одном наборе.

<a id="entry-46defeaa9865ee"></a>

### `LIMIT_MAX_STORAGE_BUFFERS_PER_UNIFORM_SET`

Значение `4` · Перечисление `Limit`

Максимальное количество [буферов хранения](https://vkguide.dev/docs/chapter-4/storage_buffers/) на унифицированный набор.

<a id="entry-16758ba3308004"></a>

### `LIMIT_MAX_STORAGE_IMAGES_PER_UNIFORM_SET`

Значение `5` · Перечисление `Limit`

Максимальное количество хранимых изображений на один унифицированный набор.

<a id="entry-e1443885e2adca"></a>

### `LIMIT_MAX_UNIFORM_BUFFERS_PER_UNIFORM_SET`

Значение `6` · Перечисление `Limit`

Максимальное количество однородных буферов на однородный набор.

<a id="entry-386797d12248c7"></a>

### `LIMIT_MAX_DRAW_INDEXED_INDEX`

Значение `7` · Перечисление `Limit`

Максимальный индекс для индексированной команды рисования.

<a id="entry-6c433d165b05a9"></a>

### `LIMIT_MAX_FRAMEBUFFER_HEIGHT`

Значение `8` · Перечисление `Limit`

Максимальная высота буфера кадра (в пикселях).

<a id="entry-b33b4ce37cf5a6"></a>

### `LIMIT_MAX_FRAMEBUFFER_WIDTH`

Значение `9` · Перечисление `Limit`

Максимальная ширина буфера кадра (в пикселях).

<a id="entry-d65b0af1354ca4"></a>

### `LIMIT_MAX_TEXTURE_ARRAY_LAYERS`

Значение `10` · Перечисление `Limit`

Максимальное количество слоев массива текстур.

<a id="entry-4be975d8cacd78"></a>

### `LIMIT_MAX_TEXTURE_SIZE_1D`

Значение `11` · Перечисление `Limit`

Максимальный поддерживаемый размер одномерной текстуры (в пикселях по одной оси).

<a id="entry-e18762cc267bab"></a>

### `LIMIT_MAX_TEXTURE_SIZE_2D`

Значение `12` · Перечисление `Limit`

Максимальный поддерживаемый размер двумерной текстуры (в пикселях по одной оси).

<a id="entry-c8093c07bc47ea"></a>

### `LIMIT_MAX_TEXTURE_SIZE_3D`

Значение `13` · Перечисление `Limit`

Максимальный поддерживаемый размер трёхмерной текстуры (в пикселях по одной оси).

<a id="entry-b374830abc4ef4"></a>

### `LIMIT_MAX_TEXTURE_SIZE_CUBE`

Значение `14` · Перечисление `Limit`

Максимальный поддерживаемый размер текстуры cubemap (в пикселях на одной оси одной грани).

<a id="entry-db3094e5e0bd4d"></a>

### `LIMIT_MAX_TEXTURES_PER_SHADER_STAGE`

Значение `15` · Перечисление `Limit`

Максимальное количество текстур на этап шейдера.

<a id="entry-4cd76916637377"></a>

### `LIMIT_MAX_SAMPLERS_PER_SHADER_STAGE`

Значение `16` · Перечисление `Limit`

Максимальное количество сэмплеров на одну стадию шейдера.

<a id="entry-dbfbdf973b7a75"></a>

### `LIMIT_MAX_STORAGE_BUFFERS_PER_SHADER_STAGE`

Значение `17` · Перечисление `Limit`

Максимальное количество [буферов хранения](https://vkguide.dev/docs/chapter-4/storage_buffers/) на этап шейдера.

<a id="entry-a5b8ed8cc9bea0"></a>

### `LIMIT_MAX_STORAGE_IMAGES_PER_SHADER_STAGE`

Значение `18` · Перечисление `Limit`

Максимальное количество хранимых изображений на каждом этапе шейдера.

<a id="entry-380f2b14e33dcb"></a>

### `LIMIT_MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE`

Значение `19` · Перечисление `Limit`

Максимальное количество однородных буферов на однородный набор.

<a id="entry-4408e052697e67"></a>

### `LIMIT_MAX_PUSH_CONSTANT_SIZE`

Значение `20` · Перечисление `Limit`

Максимальный размер константы push. Многие устройства ограничены 128 байтами, поэтому старайтесь избегать превышения 128 байт в константах push, чтобы обеспечить совместимость, даже если ваш графический процессор сообщает более высокое значение.

<a id="entry-b0204e0ac58bc2"></a>

### `LIMIT_MAX_UNIFORM_BUFFER_SIZE`

Значение `21` · Перечисление `Limit`

Максимальный размер равномерного буфера.

<a id="entry-052c74e470193e"></a>

### `LIMIT_MAX_VERTEX_INPUT_ATTRIBUTE_OFFSET`

Значение `22` · Перечисление `Limit`

Максимальное смещение атрибута входной вершины.

<a id="entry-f75b73f1be51b2"></a>

### `LIMIT_MAX_VERTEX_INPUT_ATTRIBUTES`

Значение `23` · Перечисление `Limit`

Максимальное количество входных атрибутов вершин.

<a id="entry-78e385ef4a5a80"></a>

### `LIMIT_MAX_VERTEX_INPUT_BINDINGS`

Значение `24` · Перечисление `Limit`

Максимальное количество входных привязок вершин.

<a id="entry-3ae4d231b7d7ad"></a>

### `LIMIT_MAX_VERTEX_INPUT_BINDING_STRIDE`

Значение `25` · Перечисление `Limit`

Максимальный шаг привязки входных вершин.

<a id="entry-55bd8b41038ab2"></a>

### `LIMIT_MIN_UNIFORM_BUFFER_OFFSET_ALIGNMENT`

Значение `26` · Перечисление `Limit`

Минимальное равномерное выравнивание смещения буфера.

<a id="entry-34bdb0497ac008"></a>

### `LIMIT_MAX_COMPUTE_SHARED_MEMORY_SIZE`

Значение `27` · Перечисление `Limit`

Максимальный размер разделяемой памяти для вычислительных шейдеров.

<a id="entry-aafd2577dcfc69"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_COUNT_X`

Значение `28` · Перечисление `Limit`

Максимальное количество рабочих групп для вычислительных шейдеров по оси X.

<a id="entry-d1138bb7fc20c5"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_COUNT_Y`

Значение `29` · Перечисление `Limit`

Максимальное количество рабочих групп для вычислительных шейдеров по оси Y.

<a id="entry-ddc9b8fea84bb8"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_COUNT_Z`

Значение `30` · Перечисление `Limit`

Максимальное количество рабочих групп для вычислительных шейдеров по оси Z.

<a id="entry-6f5cd6c3763fc0"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_INVOCATIONS`

Значение `31` · Перечисление `Limit`

Максимальное количество вызовов рабочей группы для вычислительных шейдеров.

<a id="entry-e61eb7648be4e2"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_SIZE_X`

Значение `32` · Перечисление `Limit`

Максимальный размер рабочей группы для вычислительных шейдеров по оси X.

<a id="entry-41241b4ea147c4"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_SIZE_Y`

Значение `33` · Перечисление `Limit`

Максимальный размер рабочей группы для вычислительных шейдеров по оси Y.

<a id="entry-fb9f0fedb3da66"></a>

### `LIMIT_MAX_COMPUTE_WORKGROUP_SIZE_Z`

Значение `34` · Перечисление `Limit`

Максимальный размер рабочей группы для вычислительных шейдеров по оси Z.

<a id="entry-e960c74175b709"></a>

### `LIMIT_MAX_VIEWPORT_DIMENSIONS_X`

Значение `35` · Перечисление `Limit`

Максимальная ширина области просмотра (в пикселях).

<a id="entry-a65c7ee3770774"></a>

### `LIMIT_MAX_VIEWPORT_DIMENSIONS_Y`

Значение `36` · Перечисление `Limit`

Максимальная высота области просмотра (в пикселях).

<a id="entry-16d94ccb940e16"></a>

### `LIMIT_METALFX_TEMPORAL_SCALER_MIN_SCALE`

Значение `46` · Перечисление `Limit`

Возвращает наименьшее значение для `ProjectSettings.rendering/scaling_3d/scale` при использовании временного апскейлера MetalFX.
**Примечание:** Возвращаемое значение умножается на коэффициент `1000000` для сохранения 6 цифр точности. Его необходимо разделить на `1000000.0` для преобразования значения в число с плавающей точкой.

<a id="entry-bcc7a2087430cc"></a>

### `LIMIT_METALFX_TEMPORAL_SCALER_MAX_SCALE`

Значение `47` · Перечисление `Limit`

Возвращает наибольшее значение для `ProjectSettings.rendering/scaling_3d/scale` при использовании временного апскейлера MetalFX.
**Примечание:** Возвращаемое значение умножается на коэффициент `1000000` для сохранения 6 цифр точности. Его необходимо разделить на `1000000.0` для преобразования значения в число с плавающей точкой.

<a id="entry-5fa7229b95dd4b"></a>

### `MEMORY_TEXTURES`

Значение `0` · Перечисление `MemoryType`

Память занята текстурами.

<a id="entry-0e21248e636574"></a>

### `MEMORY_BUFFERS`

Значение `1` · Перечисление `MemoryType`

Память, занятая буферами.

<a id="entry-a9ddeb50b4c757"></a>

### `MEMORY_TOTAL`

Значение `2` · Перечисление `MemoryType`

Общая занятая память. Это больше, чем сумма `MEMORY_TEXTURES` и `MEMORY_BUFFERS`, так как включает в себя также прочее использование памяти.

<a id="entry-89178f7e7a3332"></a>

### `INVALID_ID`

Значение `-1`

Возвращается функциями, которые возвращают идентификатор, если значение недействительно.

<a id="entry-11f4c769f8c99b"></a>

### `INVALID_FORMAT_ID`

Значение `-1`

Возвращается функциями, которые возвращают идентификатор формата, если значение недопустимо.

<a id="entry-5490a0c55e1221"></a>

### `NONE`

Значение `0` · Перечисление `BreadcrumbMarker`

Маркер хлебной крошки (breadcrumb) не будет добавлен.

<a id="entry-132f10c09dd92a"></a>

### `REFLECTION_PROBES`

Значение `65536` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"REFLECTION_PROBES"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-074fe64fe8f95c"></a>

### `SKY_PASS`

Значение `131072` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"SKY_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-2695bd9b812404"></a>

### `LIGHTMAPPER_PASS`

Значение `196608` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"LIGHTMAPPER_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-697243316223e0"></a>

### `SHADOW_PASS_DIRECTIONAL`

Значение `262144` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"SHADOW_PASS_DIRECTIONAL"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-4ca3b3ec81eb48"></a>

### `SHADOW_PASS_CUBE`

Значение `327680` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"SHADOW_PASS_CUBE"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-4e2be13062923b"></a>

### `OPAQUE_PASS`

Значение `393216` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"OPAQUE_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-c5478641cfc00f"></a>

### `ALPHA_PASS`

Значение `458752` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"ALPHA_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-451d5c77e0b919"></a>

### `TRANSPARENT_PASS`

Значение `524288` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"TRANSPARENT_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-af43315813baf8"></a>

### `POST_PROCESSING_PASS`

Значение `589824` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"POST_PROCESSING_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-0e5826221f1f45"></a>

### `BLIT_PASS`

Значение `655360` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"BLIT_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-825ac3d85dec62"></a>

### `UI_PASS`

Значение `720896` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"UI_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-11a9a1ad0ef118"></a>

### `DEBUG_PASS`

Значение `786432` · Перечисление `BreadcrumbMarker`

Во время сбоя GPU в dev или режиме отладки, сообщение об ошибке Godot будет включать `"DEBUG_PASS"` для добавленного контекста в отношении того, когда произошел сбой.

<a id="entry-14b8cf95a24a53"></a>

### `DRAW_DEFAULT_ALL`

Значение `0` · Перечисление `DrawFlags` · Битовая маска `true`

Не удаляет и не игнорирует никакие вложения.

<a id="entry-542523f9fcc149"></a>

### `DRAW_CLEAR_COLOR_0`

Значение `1` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит первую цветовую вставку.

<a id="entry-453faf76dd0041"></a>

### `DRAW_CLEAR_COLOR_1`

Значение `2` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит вторую цветную вставку.

<a id="entry-b82df97f6ac156"></a>

### `DRAW_CLEAR_COLOR_2`

Значение `4` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит третью цветовую вставку.

<a id="entry-6b794790b295c9"></a>

### `DRAW_CLEAR_COLOR_3`

Значение `8` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит четвертую цветовую вставку.

<a id="entry-6817e0324e8a35"></a>

### `DRAW_CLEAR_COLOR_4`

Значение `16` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит пятую цветовую насадку.

<a id="entry-401aa8d81d29ce"></a>

### `DRAW_CLEAR_COLOR_5`

Значение `32` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит шестую цветовую вставку.

<a id="entry-ec17f6ba6fbba8"></a>

### `DRAW_CLEAR_COLOR_6`

Значение `64` · Перечисление `DrawFlags` · Битовая маска `true`

Очистите седьмую цветовую насадку.

<a id="entry-bb8d2ecad4c633"></a>

### `DRAW_CLEAR_COLOR_7`

Значение `128` · Перечисление `DrawFlags` · Битовая маска `true`

Очистит восьмую цветовую насадку.

<a id="entry-c7192b8b1fdef3"></a>

### `DRAW_CLEAR_COLOR_MASK`

Значение `255` · Перечисление `DrawFlags` · Битовая маска `true`

Маска для очистки всех цветных насадок.

<a id="entry-b212df15bc5dfa"></a>

### `DRAW_CLEAR_COLOR_ALL`

Значение `255` · Перечисление `DrawFlags` · Битовая маска `true`

Удалить все цветные вложения.

<a id="entry-36aa471df5d9f2"></a>

### `DRAW_IGNORE_COLOR_0`

Значение `256` · Перечисление `DrawFlags` · Битовая маска `true`

Игнорируйте предыдущее содержимое первого цветного вложения.

<a id="entry-4bbde13a2e8730"></a>

### `DRAW_IGNORE_COLOR_1`

Значение `512` · Перечисление `DrawFlags` · Битовая маска `true`

Игнорируйте предыдущее содержимое второго цветного вложения.

<a id="entry-d69c042f23f031"></a>

### `DRAW_IGNORE_COLOR_2`

Значение `1024` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое третьего цветного вложения.

<a id="entry-00b2049c2f05d2"></a>

### `DRAW_IGNORE_COLOR_3`

Значение `2048` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое четвертого цветного вложения.

<a id="entry-89515f765a6a69"></a>

### `DRAW_IGNORE_COLOR_4`

Значение `4096` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое пятого цветного вложения.

<a id="entry-3cfd411ac9ae07"></a>

### `DRAW_IGNORE_COLOR_5`

Значение `8192` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое шестого цветного вложения.

<a id="entry-004ac548dd7c75"></a>

### `DRAW_IGNORE_COLOR_6`

Значение `16384` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое седьмого цветного вложения.

<a id="entry-dc4fc1cc0ea250"></a>

### `DRAW_IGNORE_COLOR_7`

Значение `32768` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое восьмого цветного вложения.

<a id="entry-fd3157294e02eb"></a>

### `DRAW_IGNORE_COLOR_MASK`

Значение `65280` · Перечисление `DrawFlags` · Битовая маска `true`

Маска для игнорирования всего предыдущего содержимого цветных вложений.

<a id="entry-71051a6fc6133c"></a>

### `DRAW_IGNORE_COLOR_ALL`

Значение `65280` · Перечисление `DrawFlags` · Битовая маска `true`

Игнорируйте предыдущее содержимое всех цветных вложений.

<a id="entry-7612038f8518e9"></a>

### `DRAW_CLEAR_DEPTH`

Значение `65536` · Перечисление `DrawFlags` · Битовая маска `true`

Очистите насадку для измерения глубины.

<a id="entry-46e8564e439d17"></a>

### `DRAW_IGNORE_DEPTH`

Значение `131072` · Перечисление `DrawFlags` · Битовая маска `true`

Игнорируйте предыдущее содержимое вложения глубины.

<a id="entry-ae1e4e20a55bb3"></a>

### `DRAW_CLEAR_STENCIL`

Значение `262144` · Перечисление `DrawFlags` · Битовая маска `true`

Снимите трафаретную насадку.

<a id="entry-3a3ba3669014cc"></a>

### `DRAW_IGNORE_STENCIL`

Значение `524288` · Перечисление `DrawFlags` · Битовая маска `true`

Не обращайте внимания на предыдущее содержимое трафарета.

<a id="entry-ab3037c4276d31"></a>

### `DRAW_CLEAR_ALL`

Значение `327935` · Перечисление `DrawFlags` · Битовая маска `true`

Удалить все вложения.

<a id="entry-991b0c1ea39ac3"></a>

### `DRAW_IGNORE_ALL`

Значение `720640` · Перечисление `DrawFlags` · Битовая маска `true`

Игнорируйте предыдущее содержимое всех вложений.

## Реализация в исходниках

- [modules/mono/glue/GodotSharp/GodotSharp/Compat.cs](../source/modules/6813521cedc1d0.html)
- [servers/rendering/rendering_device.compat.inc](../source/servers/2a176071e9f976.html)
- [servers/rendering/rendering_device.cpp](../source/servers/9e25413e59aed0.html)
- [servers/rendering/rendering_device.h](../source/servers/6a0ba0d55e06e0.html)
