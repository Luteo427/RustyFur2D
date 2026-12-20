# RDSamplerState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDSamplerState.xml)

Состояние сэмплера (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-0a9ae12751db31"></a>

### `anisotropy_max`

Тип `float` · Запись `set_anisotropy_max` · Чтение `get_anisotropy_max` · По умолчанию `1.0`

Максимальная анизотропия, которая может использоваться при сэмплировании. Эффективно только если `use_anisotropy` равно `true`. Более высокие значения приводят к более резкому сэмплеру на косых углах за счет производительности (из-за пропускной способности памяти). Это значение может быть ограничено используемым графическим оборудованием. Большинство графических устройств поддерживают только значения до `16.0`.
Если `anisotropy_max` равно `1.0`, принудительно отключает анизотропию, даже если `use_anisotropy` равно `true`.

<a id="entry-fbad32badfae63"></a>

### `border_color`

Тип `int` · Запись `set_border_color` · Чтение `get_border_color` · Перечисление `RenderingDevice.SamplerBorderColor` · По умолчанию `2`

Цвет границы, который будет возвращен при выборке за пределами границ сэмплера, а также в режимах `repeat_u`, `repeat_v` или `repeat_w` повторение отключено.

<a id="entry-ee6bef0c1f51f7"></a>

### `compare_op`

Тип `int` · Запись `set_compare_op` · Чтение `get_compare_op` · Перечисление `RenderingDevice.CompareOperator` · По умолчанию `7`

Операция сравнения для использования. Действует только если `enable_compare` равно `true`.

<a id="entry-c6f63cc97e4812"></a>

### `enable_compare`

Тип `bool` · Запись `set_enable_compare` · Чтение `get_enable_compare` · По умолчанию `false`

Если `true`, возвращаемые значения будут основаны на операции сравнения, определенной в `compare_op`. Это аппаратный подход, поэтому он быстрее, чем выполнение этого вручную в шейдере. Например, операции сравнения используются для рендеринга карты теней путем сравнения значений глубины из сэмплера теней.

<a id="entry-8d9e4d746fe661"></a>

### `lod_bias`

Тип `float` · Запись `set_lod_bias` · Чтение `get_lod_bias` · По умолчанию `0.0`

Смещение LOD mipmap для использования. Положительные значения сделают сэмплер более размытым на заданном расстоянии, а отрицательные значения сделают сэмплер более резким на заданном расстоянии (с риском выглядеть зернистым). Рекомендуемые значения находятся в диапазоне от `-0.5` до `0.0`. Эффективно только в том случае, если у сэмплера есть доступные mip-карты.

<a id="entry-f703273e26d0ac"></a>

### `mag_filter`

Тип `int` · Запись `set_mag_filter` · Чтение `get_mag_filter` · Перечисление `RenderingDevice.SamplerFilter` · По умолчанию `0`

Фильтр увеличения сэмплера. Это метод фильтрации, используемый при сэмплировании текселей, которые кажутся больше пикселей на экране.

<a id="entry-514e3118481241"></a>

### `max_lod`

Тип `float` · Запись `set_max_lod` · Чтение `get_max_lod` · По умолчанию `1e+20`

Максимальное смещение LOD mipmap для отображения (минимальное разрешение). Действует только в том случае, если у сэмплера есть доступные mipmaps.

<a id="entry-636811fa76079d"></a>

### `min_filter`

Тип `int` · Запись `set_min_filter` · Чтение `get_min_filter` · Перечисление `RenderingDevice.SamplerFilter` · По умолчанию `0`

Фильтр минификации сэмплера. Это метод фильтрации, используемый при сэмплировании текселей, которые кажутся меньше пикселей на экране.

<a id="entry-9528be4d99c2f9"></a>

### `min_lod`

Тип `float` · Запись `set_min_lod` · Чтение `get_min_lod` · По умолчанию `0.0`

Минимальное смещение LOD mipmap для отображения (максимальное разрешение). Действует только в том случае, если у сэмплера есть доступные mipmaps.

<a id="entry-fe08707cc4628a"></a>

### `mip_filter`

Тип `int` · Запись `set_mip_filter` · Чтение `get_mip_filter` · Перечисление `RenderingDevice.SamplerFilter` · По умолчанию `0`

Метод фильтрации, используемый для MIP-текстур.

<a id="entry-a1993ccaac27b4"></a>

### `repeat_u`

Тип `int` · Запись `set_repeat_u` · Чтение `get_repeat_u` · Перечисление `RenderingDevice.SamplerRepeatMode` · По умолчанию `2`

Режим повтора для использования вдоль оси U координат UV. Это влияет на возвращаемые значения, если выборка выполняется за пределами границ UV.

<a id="entry-fe3939361353b5"></a>

### `repeat_v`

Тип `int` · Запись `set_repeat_v` · Чтение `get_repeat_v` · Перечисление `RenderingDevice.SamplerRepeatMode` · По умолчанию `2`

Режим повтора для использования вдоль оси V координат UV. Это влияет на возвращаемые значения, если выборка выполняется за пределами границ UV.

<a id="entry-d4bd1d1dd9c857"></a>

### `repeat_w`

Тип `int` · Запись `set_repeat_w` · Чтение `get_repeat_w` · Перечисление `RenderingDevice.SamplerRepeatMode` · По умолчанию `2`

Режим повтора для использования вдоль оси W координат UV. Это влияет на возвращаемые значения, если выборка происходит за пределами границ UV. Действует только для 3D-сэмплеров.

<a id="entry-cf75a36b7eee86"></a>

### `unnormalized_uvw`

Тип `bool` · Запись `set_unnormalized_uvw` · Чтение `get_unnormalized_uvw` · По умолчанию `false`

Если `true`, текстура будет сэмплироваться с координатами в диапазоне от 0 до разрешения текстуры. В противном случае координаты будут нормализованы и будут находиться в диапазоне от 0 до 1.

<a id="entry-f539234ae003a8"></a>

### `use_anisotropy`

Тип `bool` · Запись `set_use_anisotropy` · Чтение `get_use_anisotropy` · По умолчанию `false`

Если `true`, выполнить анизотропную выборку. См. `anisotropy_max`.

## Дополнительные методы в дампе Windows

<a id="entry-dc4fcc059ed6ee"></a>

### `set_mag_filter(p_member: enum::RenderingDevice.SamplerFilter) → void`

Записывает значение свойства `mag_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22ce2d7db8e8df"></a>

### `get_mag_filter() → enum::RenderingDevice.SamplerFilter`

Возвращает значение свойства `mag_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ddcce624f99eb"></a>

### `set_min_filter(p_member: enum::RenderingDevice.SamplerFilter) → void`

Записывает значение свойства `min_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-efc5c20ac2d6ea"></a>

### `get_min_filter() → enum::RenderingDevice.SamplerFilter`

Возвращает значение свойства `min_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-21dc0c8e7ea7ec"></a>

### `set_mip_filter(p_member: enum::RenderingDevice.SamplerFilter) → void`

Записывает значение свойства `mip_filter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2432f35571a30b"></a>

### `get_mip_filter() → enum::RenderingDevice.SamplerFilter`

Возвращает значение свойства `mip_filter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dffcdbbac2d983"></a>

### `set_repeat_u(p_member: enum::RenderingDevice.SamplerRepeatMode) → void`

Записывает значение свойства `repeat_u`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3b95ee4f449117"></a>

### `get_repeat_u() → enum::RenderingDevice.SamplerRepeatMode`

Возвращает значение свойства `repeat_u`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7cfa46f29275d9"></a>

### `set_repeat_v(p_member: enum::RenderingDevice.SamplerRepeatMode) → void`

Записывает значение свойства `repeat_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2798ab47a8d75"></a>

### `get_repeat_v() → enum::RenderingDevice.SamplerRepeatMode`

Возвращает значение свойства `repeat_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-af08d8b63ab35b"></a>

### `set_repeat_w(p_member: enum::RenderingDevice.SamplerRepeatMode) → void`

Записывает значение свойства `repeat_w`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f14e4a08ce8930"></a>

### `get_repeat_w() → enum::RenderingDevice.SamplerRepeatMode`

Возвращает значение свойства `repeat_w`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8fff63ddd91e4f"></a>

### `set_lod_bias(p_member: float) → void`

Записывает значение свойства `lod_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-016eba1725c0a5"></a>

### `get_lod_bias() → float`

Возвращает значение свойства `lod_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-04ef3690c8c221"></a>

### `set_use_anisotropy(p_member: bool) → void`

Записывает значение свойства `use_anisotropy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48d10d5d0b4281"></a>

### `get_use_anisotropy() → bool`

Возвращает значение свойства `use_anisotropy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b62b9679ab9a25"></a>

### `set_anisotropy_max(p_member: float) → void`

Записывает значение свойства `anisotropy_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f1c5e96c3914b0"></a>

### `get_anisotropy_max() → float`

Возвращает значение свойства `anisotropy_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e33a38ebafd691"></a>

### `set_enable_compare(p_member: bool) → void`

Записывает значение свойства `enable_compare`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1cc562476eb81f"></a>

### `get_enable_compare() → bool`

Возвращает значение свойства `enable_compare`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3615b095dbc0d2"></a>

### `set_compare_op(p_member: enum::RenderingDevice.CompareOperator) → void`

Записывает значение свойства `compare_op`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ce4b3a38b38a6"></a>

### `get_compare_op() → enum::RenderingDevice.CompareOperator`

Возвращает значение свойства `compare_op`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fd0fd4ad55549a"></a>

### `set_min_lod(p_member: float) → void`

Записывает значение свойства `min_lod`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1f53a6bce18f65"></a>

### `get_min_lod() → float`

Возвращает значение свойства `min_lod`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1cfcc5300f862e"></a>

### `set_max_lod(p_member: float) → void`

Записывает значение свойства `max_lod`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-585c6a46a05c9b"></a>

### `get_max_lod() → float`

Возвращает значение свойства `max_lod`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2ba8b7a68b74a"></a>

### `set_border_color(p_member: enum::RenderingDevice.SamplerBorderColor) → void`

Записывает значение свойства `border_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d398fa4efac271"></a>

### `get_border_color() → enum::RenderingDevice.SamplerBorderColor`

Возвращает значение свойства `border_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e998564e93809d"></a>

### `set_unnormalized_uvw(p_member: bool) → void`

Записывает значение свойства `unnormalized_uvw`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-41e23bbedf44ea"></a>

### `get_unnormalized_uvw() → bool`

Возвращает значение свойства `unnormalized_uvw`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
