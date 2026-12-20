# RDPipelineRasterizationState

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RDPipelineRasterizationState.xml)

Состояние растеризации конвейера (используется [RenderingDevice](type-RenderingDevice.md)).

Этот объект используется [RenderingDevice](type-RenderingDevice.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-d7143d537af87e"></a>

### `cull_mode`

Тип `int` · Запись `set_cull_mode` · Чтение `get_cull_mode` · Перечисление `RenderingDevice.PolygonCullMode` · По умолчанию `0`

Режим отбраковки, используемый при рисовании полигонов, который определяет, будут ли скрыты передние или задние грани.

<a id="entry-c6e4b3cf608795"></a>

### `depth_bias_clamp`

Тип `float` · Запись `set_depth_bias_clamp` · Чтение `get_depth_bias_clamp` · По умолчанию `0.0`

Предел того, насколько может быть смещено каждое значение глубины. Если отрицательно, то служит минимальным значением, а если положительно, то служит максимальным значением.

<a id="entry-eacff3e150dcd4"></a>

### `depth_bias_constant_factor`

Тип `float` · Запись `set_depth_bias_constant_factor` · Чтение `get_depth_bias_constant_factor` · По умолчанию `0.0`

Постоянное смещение, добавляемое к каждому значению глубины. Применяется после `depth_bias_slope_factor`.

<a id="entry-0595df2ba08d6a"></a>

### `depth_bias_enabled`

Тип `bool` · Запись `set_depth_bias_enabled` · Чтение `get_depth_bias_enabled` · По умолчанию `false`

Если `true`, каждое сгенерированное значение глубины будет смещено на некоторую величину. Конкретная величина генерируется для каждого полигона на основе значений `depth_bias_slope_factor` и `depth_bias_constant_factor`.

<a id="entry-e22f260b11073f"></a>

### `depth_bias_slope_factor`

Тип `float` · Запись `set_depth_bias_slope_factor` · Чтение `get_depth_bias_slope_factor` · По умолчанию `0.0`

Постоянная шкала, применяемая к наклону глубины каждого полигона. Применялась до `depth_bias_constant_factor`.

<a id="entry-acf72313cddd04"></a>

### `discard_primitives`

Тип `bool` · Запись `set_discard_primitives` · Чтение `get_discard_primitives` · По умолчанию `false`

Если `true`, примитивы отбрасываются непосредственно перед этапом растеризации.

<a id="entry-12a236baeecdc3"></a>

### `enable_depth_clamp`

Тип `bool` · Запись `set_enable_depth_clamp` · Чтение `get_enable_depth_clamp` · По умолчанию `false`

Если `true`, значения глубины ограничиваются минимальной и максимальной глубиной соответствующего окна просмотра.

<a id="entry-eb6bc4e77cba90"></a>

### `front_face`

Тип `int` · Запись `set_front_face` · Чтение `get_front_face` · Перечисление `RenderingDevice.PolygonFrontFace` · По умолчанию `0`

Порядок намотки, используемый для определения того, какая грань треугольника считается его передней гранью.

<a id="entry-57272a9132923b"></a>

### `line_width`

Тип `float` · Запись `set_line_width` · Чтение `get_line_width` · По умолчанию `1.0`

Ширина линии, используемая при рисовании линий (в пикселях). Толстые линии могут не поддерживаться на всех аппаратных средствах.

<a id="entry-c52b532303876e"></a>

### `patch_control_points`

Тип `int` · Запись `set_patch_control_points` · Чтение `get_patch_control_points` · По умолчанию `1`

Количество контрольных точек, используемых при рисовании патча с включенной тесселяцией. Более высокие значения приводят к более высокому качеству за счет производительности.

<a id="entry-ae2813d87b3a09"></a>

### `wireframe`

Тип `bool` · Запись `set_wireframe` · Чтение `get_wireframe` · По умолчанию `false`

Если `true`, выполняется каркасная визуализация треугольников вместо плоской или текстурированной визуализации.

## Дополнительные методы в дампе Windows

<a id="entry-9b3ac1c6446042"></a>

### `set_enable_depth_clamp(p_member: bool) → void`

Записывает значение свойства `enable_depth_clamp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a9b8ee78db2a57"></a>

### `get_enable_depth_clamp() → bool`

Возвращает значение свойства `enable_depth_clamp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ecb49fa8a809ef"></a>

### `set_discard_primitives(p_member: bool) → void`

Записывает значение свойства `discard_primitives`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e1021282b1f77"></a>

### `get_discard_primitives() → bool`

Возвращает значение свойства `discard_primitives`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-73643c4cc3d314"></a>

### `set_wireframe(p_member: bool) → void`

Записывает значение свойства `wireframe`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2e20c4162bbd2d"></a>

### `get_wireframe() → bool`

Возвращает значение свойства `wireframe`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-015f21f925cf86"></a>

### `set_cull_mode(p_member: enum::RenderingDevice.PolygonCullMode) → void`

Записывает значение свойства `cull_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9d70019c289a56"></a>

### `get_cull_mode() → enum::RenderingDevice.PolygonCullMode`

Возвращает значение свойства `cull_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e013e6e3345d4c"></a>

### `set_front_face(p_member: enum::RenderingDevice.PolygonFrontFace) → void`

Записывает значение свойства `front_face`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c6278dc7faf75c"></a>

### `get_front_face() → enum::RenderingDevice.PolygonFrontFace`

Возвращает значение свойства `front_face`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-60303a6272ee73"></a>

### `set_depth_bias_enabled(p_member: bool) → void`

Записывает значение свойства `depth_bias_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-de9dcc7e13b18c"></a>

### `get_depth_bias_enabled() → bool`

Возвращает значение свойства `depth_bias_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9e66058ff7369a"></a>

### `set_depth_bias_constant_factor(p_member: float) → void`

Записывает значение свойства `depth_bias_constant_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b1a84f960d0803"></a>

### `get_depth_bias_constant_factor() → float`

Возвращает значение свойства `depth_bias_constant_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f6ae11db5ce426"></a>

### `set_depth_bias_clamp(p_member: float) → void`

Записывает значение свойства `depth_bias_clamp`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-567b7aa8bf6f25"></a>

### `get_depth_bias_clamp() → float`

Возвращает значение свойства `depth_bias_clamp`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-64d01792a5733e"></a>

### `set_depth_bias_slope_factor(p_member: float) → void`

Записывает значение свойства `depth_bias_slope_factor`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ed0b7e9b06041a"></a>

### `get_depth_bias_slope_factor() → float`

Возвращает значение свойства `depth_bias_slope_factor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bf0c28a6a206db"></a>

### `set_line_width(p_member: float) → void`

Записывает значение свойства `line_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-782627fef1d166"></a>

### `get_line_width() → float`

Возвращает значение свойства `line_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-399383443d74f0"></a>

### `set_patch_control_points(p_member: int) → void`

Записывает значение свойства `patch_control_points`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a5753d3523f569"></a>

### `get_patch_control_points() → int`

Возвращает значение свойства `patch_control_points`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/rendering/rendering_device_binds.h](../source/servers/6a6a3208b0af7c.html)
