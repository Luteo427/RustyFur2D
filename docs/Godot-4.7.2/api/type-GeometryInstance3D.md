# GeometryInstance3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/GeometryInstance3D.xml)

Базовый узел для визуальных экземпляров на основе геометрии.

Базовый узел для визуальных экземпляров на основе геометрии. Имеет некоторые общие функции, такие как видимость и пользовательские материалы.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [Visibility ranges (HLOD)](../manual/tutorials/3d/visibility_ranges.html)

## Методы

<a id="entry-cc359b73da7353"></a>

### `get_instance_shader_parameter(name: StringName) → Variant`

[visual_instance_3d.cpp, строка 419](../source/scene/c2c3402c3f5252.html#f46)

Модификаторы `const`

Получить значение параметра шейдера, установленное для данного экземпляра.

<a id="entry-4c215e8300dc38"></a>

### `set_instance_shader_parameter(name: StringName, value: Variant) → void`

[visual_instance_3d.cpp, строка 403](../source/scene/c2c3402c3f5252.html#f45)

Установите значение шейдерной униформы только для этого экземпляра ([per-instance униформа](../manual/tutorials/shaders/shader_reference/shading_language.html#per-instance-uniforms)). См. также `ShaderMaterial.set_shader_parameter`, чтобы назначить униформу для всех экземпляров, использующих один и тот же [ShaderMaterial](type-ShaderMaterial.md).
**Примечание:** Чтобы шейдерную униформу можно было назначать для каждого экземпляра, она *должна* быть определена с помощью `instance uniform ...`, а не `uniform ...` в коде шейдера.
**Примечание:** `name` чувствительна к регистру и должна точно соответствовать имени униформы в коде (а не заглавному имени в инспекторе).
**Примечание:** Униформы шейдера для каждого экземпляра доступны только в шейдерах Spatial и CanvasItem, но не для шейдеров Fog, Sky или Particles.

## Свойства

<a id="entry-97b0a13bdc15ca"></a>

### `cast_shadow`

Тип `int` · Запись `set_cast_shadows_setting` · Чтение `get_cast_shadows_setting` · Перечисление `GeometryInstance3D.ShadowCastingSetting` · По умолчанию `1`

Режим, используемый для отбрасывания теней в данном случае.

<a id="entry-56ac30eb97fecc"></a>

### `custom_aabb`

Тип `AABB` · Запись `set_custom_aabb` · Чтение `get_custom_aabb` · По умолчанию `AABB(0, 0, 0, 0, 0, 0)`

Заменяет ограничивающий прямоугольник этого узла пользовательским. Это можно использовать, чтобы избежать дорогостоящего пересчета [AABB](type-AABB.md), который происходит при использовании скелета с [MeshInstance3D](type-MeshInstance3D.md), или для точного контроля над ограничивающим прямоугольником [MeshInstance3D](type-MeshInstance3D.md). Чтобы использовать AABB по умолчанию, установите значение [AABB](type-AABB.md) со всеми полями, установленными на `0.0`. Чтобы избежать отсечения по пирамиде видимости, установите `custom_aabb` на очень большой AABB, который охватывает весь ваш игровой мир, например, `AABB(-10000, -10000, -10000, 20000, 20000, 20000)`. Чтобы отключить все формы отсечения (включая окклюзию и отсечение слоев), вызовите метод `RenderingServer.instance_set_ignore_culling` для объекта [GeometryInstance3D](type-GeometryInstance3D.md) с его [RID](type-RID.md).

<a id="entry-cda569c1cec82a"></a>

### `extra_cull_margin`

Тип `float` · Запись `set_extra_cull_margin` · Чтение `get_extra_cull_margin` · По умолчанию `0.0`

Дополнительное расстояние, добавленное к ограничивающему прямоугольнику GeometryInstance3D ([AABB](type-AABB.md)) для увеличения его области отбраковки.

<a id="entry-75361fe86cb8e2"></a>

### `gi_lightmap_scale`

Тип `int` · Запись `set_lightmap_scale` · Чтение `get_lightmap_scale` · Перечисление `GeometryInstance3D.LightmapScale` · По умолчанию `0`

Плотность текселей, используемая для отображения освещения в [LightmapGI](type-LightmapGI.md).

**deprecated** Вместо этого используйте `gi_lightmap_texel_scale`.

<a id="entry-5b1d612010acf8"></a>

### `gi_lightmap_texel_scale`

Тип `float` · Запись `set_lightmap_texel_scale` · Чтение `get_lightmap_texel_scale` · По умолчанию `1.0`

Плотность текселей для использования при отображении освещения в [LightmapGI](type-LightmapGI.md). Большие значения масштаба обеспечивают более высокое разрешение в карте освещения, что может привести к более резким теням для источников света, которые имеют как прямой, так и непрямой свет, запеченный. Однако большие значения масштаба также увеличат пространство, занимаемое сеткой в текстуре карты освещения, что увеличивает требования к памяти, хранению и времени запекания. При использовании одной сетки в разных масштабах рассмотрите возможность корректировки этого значения, чтобы сохранить плотность текселей карты освещения одинаковой для всех сеток.
Например, удвоение `gi_lightmap_texel_scale` удваивает разрешение текстуры карты освещения для этого объекта *на каждой оси*, поэтому это *учетверит* количество текселей.

<a id="entry-a182113dc8ac11"></a>

### `gi_mode`

Тип `int` · Запись `set_gi_mode` · Чтение `get_gi_mode` · Перечисление `GeometryInstance3D.GIMode` · По умолчанию `1` · keywords `global_illumination_mode, light_bake_mode`

Режим глобального освещения для использования во всей геометрии. Чтобы избежать непоследовательных результатов, используйте режим, который соответствует назначению сетки во время игры (статичный/динамичный).
**Примечание:** Режим запекания источников света также повлияет на рендеринг глобального освещения. См. `Light3D.light_bake_mode`.

<a id="entry-3b497e66e26ce8"></a>

### `ignore_occlusion_culling`

Тип `bool` · Запись `set_ignore_occlusion_culling` · Чтение `is_ignoring_occlusion_culling` · По умолчанию `false`

Если `true`, отключает отсечение окклюзии для этого экземпляра. Полезно для гизмо, которые должны быть визуализированы даже при использовании отсечения окклюзии.
**Примечание:** `ignore_occlusion_culling` не влияет на отсечение усеченной пирамиды (что происходит, когда объект не виден из-за угла камеры). Чтобы избежать отсечения усеченной пирамиды, установите `custom_aabb` на очень большой AABB, который охватывает весь ваш игровой мир, например, `AABB(-10000, -10000, -10000, 20000, 20000, 20000)`.

<a id="entry-8d9e4d746fe661"></a>

### `lod_bias`

Тип `float` · Запись `set_lod_bias` · Чтение `get_lod_bias` · По умолчанию `1.0`

Изменяет скорость перехода сетки на более низкий уровень детализации. Значение 0 принудительно переведет сетку на самый низкий уровень детализации, значение 1 будет использовать настройки по умолчанию, а более высокие значения будут поддерживать сетку на более высоком уровне детализации на более дальних расстояниях.
Полезно для тестирования переходов уровня детализации в редакторе.

<a id="entry-8f8abdecbb641a"></a>

### `material_overlay`

Тип `Material` · Запись `set_material_overlay` · Чтение `get_material_overlay`

Наложение материала на всю геометрию.
Если материал назначен этому свойству, он будет отображаться поверх любого другого активного материала для всех поверхностей.

<a id="entry-69e8e8a085254e"></a>

### `material_override`

Тип `Material` · Запись `set_material_override` · Чтение `get_material_override`

Переопределение материала для всей геометрии.
Если этому свойству назначен материал, он будет использоваться вместо любого материала, установленного в любом слоте материала сетки.

<a id="entry-3e8a875ef4076b"></a>

### `transparency`

Тип `float` · Запись `set_transparency` · Чтение `get_transparency` · По умолчанию `0.0` · keywords `opacity`

Прозрачность, применяемая ко всей геометрии (как множитель существующей прозрачности материалов). `0.0` полностью непрозрачен, а `1.0` полностью прозрачен. Значения больше `0.0` (исключительно) заставят материалы геометрии проходить через прозрачный конвейер, который медленнее рендерится и может вызывать проблемы рендеринга из-за неправильной сортировки прозрачности. Однако, в отличие от использования прозрачного материала, установка `transparent` на значение больше `0.0` (исключительно) *не* отключит рендеринг теней.
В пространственных (Spatial) шейдерах `1.0 - transparent` устанавливается как значение по умолчанию встроенного `ALPHA`.
**Примечание:** `transparency` ограничена между `0.0` и `1.0`, поэтому это свойство нельзя использовать для того, чтобы сделать прозрачные материалы более непрозрачными, чем они есть изначально.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+. При использовании метода рендеринга Mobile или Compatibility `transparency` игнорируется и всегда считается равной `0.0`.

<a id="entry-3a7cec1eacc770"></a>

### `visibility_range_begin`

Тип `float` · Запись `set_visibility_range_begin` · Чтение `get_visibility_range_begin` · По умолчанию `0.0` · keywords `lod_begin, hlod_begin`

Начальное расстояние, с которого GeometryInstance3D будет виден, принимая во внимание также `visibility_range_begin_margin`. Значение по умолчанию 0 используется для отключения проверки диапазона.

<a id="entry-067c1f2fc78b00"></a>

### `visibility_range_begin_margin`

Тип `float` · Запись `set_visibility_range_begin_margin` · Чтение `get_visibility_range_begin_margin` · По умолчанию `0.0` · keywords `lod_begin_margin, hlod_begin_margin`

Запас для порога `vision_range_begin`. GeometryInstance3D изменит свое состояние видимости только тогда, когда оно превысит или упадет ниже порога `vision_range_begin` на эту величину.
Если `vision_range_fade_mode` равно `VISIBILITY_RANGE_FADE_DISABLED`, это действует как расстояние гистерезиса. Если `vision_range_fade_mode` равно `VISIBILITY_RANGE_FADE_SELF` или `VISIBILITY_RANGE_FADE_DEPENDENCIES`, это действует как расстояние перехода с затуханием и должно быть установлено на значение больше `0.0`, чтобы эффект был заметен.

<a id="entry-afe66f943c54e3"></a>

### `visibility_range_end`

Тип `float` · Запись `set_visibility_range_end` · Чтение `get_visibility_range_end` · По умолчанию `0.0` · keywords `lod_end, hlod_end`

Расстояние, с которого GeometryInstance3D будет скрыт, принимая во внимание также `visibility_range_end_margin`. Значение по умолчанию 0 используется для отключения проверки диапазона.

<a id="entry-508526b31dca81"></a>

### `visibility_range_end_margin`

Тип `float` · Запись `set_visibility_range_end_margin` · Чтение `get_visibility_range_end_margin` · По умолчанию `0.0` · keywords `lod_end_margin, hlod_end_margin`

Запас для порога `vision_range_end`. GeometryInstance3D изменит свое состояние видимости только тогда, когда оно превысит или упадет ниже порога `vision_range_end` на эту величину.
Если `vision_range_fade_mode` равно `VISIBILITY_RANGE_FADE_DISABLED`, это действует как расстояние гистерезиса. Если `vision_range_fade_mode` равно `VISIBILITY_RANGE_FADE_SELF` или `VISIBILITY_RANGE_FADE_DEPENDENCIES`, это действует как расстояние перехода с затуханием и должно быть установлено на значение больше `0.0`, чтобы эффект был заметен.

<a id="entry-eb2eb26e6629cd"></a>

### `visibility_range_fade_mode`

Тип `int` · Запись `set_visibility_range_fade_mode` · Чтение `get_visibility_range_fade_mode` · Перечисление `GeometryInstance3D.VisibilityRangeFadeMode` · По умолчанию `0` · keywords `lod_fade_mode, hlod_fade_mode`

Управляет тем, какие экземпляры будут исчезать при приближении к границам диапазона видимости.

## Константы и перечисления

<a id="entry-d5f93c4a3fe24e"></a>

### `SHADOW_CASTING_SETTING_OFF`

Значение `0` · Перечисление `ShadowCastingSetting`

Не будет отбрасывать тени. Используйте это для улучшения производительности для мелкой геометрии, которая вряд ли будет отбрасывать заметные тени (например, мусор).

<a id="entry-e3fa34c009be5f"></a>

### `SHADOW_CASTING_SETTING_ON`

Значение `1` · Перечисление `ShadowCastingSetting`

Будет отбрасывать тени от всех видимых граней в GeometryInstance3D.
Будет учитываться отбраковка, поэтому грани, которые не визуализируются, не будут учитываться при отбрасывании тени.

<a id="entry-72899bce4e3644"></a>

### `SHADOW_CASTING_SETTING_DOUBLE_SIDED`

Значение `2` · Перечисление `ShadowCastingSetting`

Будут отбрасывать тени от всех видимых граней в GeometryInstance3D.
Не будут учитываться отбраковки, поэтому при отбрасывании тени будут учитываться все грани.

<a id="entry-ca66a3432353ab"></a>

### `SHADOW_CASTING_SETTING_SHADOWS_ONLY`

Значение `3` · Перечисление `ShadowCastingSetting`

Покажет только тени, отбрасываемые этим объектом.
Другими словами, сама сетка не будет видна, будут видны только тени, отбрасываемые сеткой.

<a id="entry-1affb793d7484e"></a>

### `GI_MODE_DISABLED`

Значение `0` · Перечисление `GIMode`

Отключенный режим глобального освещения. Используйте для динамических объектов, которые не вносят вклад в глобальное освещение (например, персонажей). При использовании [VoxelGI](type-VoxelGI.md) и SDFGI геометрия будет *получать* непрямое освещение и отражения, но геометрия не будет учитываться при запекании GI.

<a id="entry-dc11cd962f32cd"></a>

### `GI_MODE_STATIC`

Значение `1` · Перечисление `GIMode`

Режим запеченного глобального освещения. Используется для статических объектов, которые способствуют глобальному освещению (например, геометрия уровня). Этот режим GI эффективен при использовании [VoxelGI](type-VoxelGI.md), SDFGI и [LightmapGI](type-LightmapGI.md).

<a id="entry-26a5ec7f409ece"></a>

### `GI_MODE_DYNAMIC`

Значение `2` · Перечисление `GIMode`

Режим динамического глобального освещения. Используется для динамических объектов, которые способствуют глобальному освещению. Этот режим GI эффективен только при использовании [VoxelGI](type-VoxelGI.md), но он оказывает большее влияние на производительность, чем `GI_MODE_STATIC`. При использовании других методов GI это будет действовать так же, как `GI_MODE_DISABLED`. При использовании [LightmapGI](type-LightmapGI.md) объект будет получать непрямое освещение с помощью зондов карты освещения вместо использования запеченной текстуры карты освещения.

<a id="entry-43b46c9ea02125"></a>

### `LIGHTMAP_SCALE_1X`

Значение `0` · Перечисление `LightmapScale`

Стандартная плотность текселей для светового отображения с помощью [LightmapGI](type-LightmapGI.md).

**deprecated** Вместо этого используйте `gi_lightmap_texel_scale`.

<a id="entry-ad98ef68cd4265"></a>

### `LIGHTMAP_SCALE_2X`

Значение `1` · Перечисление `LightmapScale`

Умножает плотность текселей на 2× для отображения освещения с помощью [LightmapGI](type-LightmapGI.md). Чтобы обеспечить постоянство плотности текселей, используйте это при масштабировании сетки с коэффициентом от 1,5 до 3,0.

**deprecated** Вместо этого используйте `gi_lightmap_texel_scale`.

<a id="entry-ed3846f95c0140"></a>

### `LIGHTMAP_SCALE_4X`

Значение `2` · Перечисление `LightmapScale`

Умножает плотность текселей на 4× для отображения освещения с помощью [LightmapGI](type-LightmapGI.md). Чтобы обеспечить постоянство плотности текселей, используйте это при масштабировании сетки с коэффициентом от 3,0 до 6,0.

**deprecated** Вместо этого используйте `gi_lightmap_texel_scale`.

<a id="entry-18094fd3369a0b"></a>

### `LIGHTMAP_SCALE_8X`

Значение `3` · Перечисление `LightmapScale`

Умножает плотность текселей на 8× для отображения освещения с помощью [LightmapGI](type-LightmapGI.md). Чтобы обеспечить постоянство плотности текселей, используйте это при масштабировании сетки с коэффициентом больше 6,0.

**deprecated** Вместо этого используйте `gi_lightmap_texel_scale`.

<a id="entry-71f1d277d45976"></a>

### `LIGHTMAP_SCALE_MAX`

Значение `4` · Перечисление `LightmapScale`

Представляет размер перечисления `LightmapScale`.

**deprecated** Вместо этого используйте `gi_lightmap_texel_scale`.

<a id="entry-b0e337904441c8"></a>

### `VISIBILITY_RANGE_FADE_DISABLED`

Значение `0` · Перечисление `VisibilityRangeFadeMode`

Не будет затухать ни сам, ни его видимые зависимости, вместо этого будет использоваться гистерезис. Это самый быстрый подход к ручному LOD, но он может привести к заметным переходам LOD в зависимости от того, как созданы сетки LOD. Для получения дополнительной информации см. `visibility_range_begin` и `Node3D.visibility_parent`.

<a id="entry-ef04f8398f191b"></a>

### `VISIBILITY_RANGE_FADE_SELF`

Значение `1` · Перечисление `VisibilityRangeFadeMode`

Будет постепенно исчезать при достижении границ своего диапазона видимости. Это медленнее, чем `VISIBILITY_RANGE_FADE_DISABLED`, но может обеспечить более плавные переходы. Диапазон постепенного исчезновения определяется `vision_range_begin_margin` и `vision_range_end_margin`.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+. При использовании метода рендеринга Mobile или Compatibility этот режим действует как `VISIBILITY_RANGE_FADE_DISABLED`, но с отключенным гистерезисом.

<a id="entry-aec03b9534fc59"></a>

### `VISIBILITY_RANGE_FADE_DEPENDENCIES`

Значение `2` · Перечисление `VisibilityRangeFadeMode`

Будет постепенно проявлять свои зависимости видимости (см. `Node3D.visibility_parent`) при достижении границ своего собственного диапазона видимости. Это медленнее, чем `VISIBILITY_RANGE_FADE_DISABLED`, но может обеспечить более плавные переходы. Диапазон затухания определяется `vision_range_begin_margin` и `vision_range_end_margin`.
**Примечание:** Поддерживается только при использовании метода рендеринга Forward+. При использовании метода рендеринга Mobile или Compatibility этот режим действует как `VISIBILITY_RANGE_FADE_DISABLED`, но с отключенным гистерезисом.

## Дополнительные методы в дампе Windows

<a id="entry-0ba4bad66795db"></a>

### `set_material_override(material: Material) → void`

[visual_instance_3d.cpp, строка 218](../source/scene/c2c3402c3f5252.html#f19)

Записывает значение свойства `material_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7f2770259016a1"></a>

### `get_material_override() → Material`

[visual_instance_3d.cpp, строка 229](../source/scene/c2c3402c3f5252.html#f20)

Возвращает значение свойства `material_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c152501f6169e"></a>

### `set_material_overlay(material: Material) → void`

[visual_instance_3d.cpp, строка 233](../source/scene/c2c3402c3f5252.html#f21)

Записывает значение свойства `material_overlay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c2374ea6dac075"></a>

### `get_material_overlay() → Material`

[visual_instance_3d.cpp, строка 238](../source/scene/c2c3402c3f5252.html#f22)

Возвращает значение свойства `material_overlay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0f841dccd459c5"></a>

### `set_cast_shadows_setting(shadow_casting_setting: enum::GeometryInstance3D.ShadowCastingSetting) → void`

[visual_instance_3d.cpp, строка 373](../source/scene/c2c3402c3f5252.html#f39)

Записывает значение свойства `cast_shadow`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4db846153b826a"></a>

### `get_cast_shadows_setting() → enum::GeometryInstance3D.ShadowCastingSetting`

[visual_instance_3d.cpp, строка 379](../source/scene/c2c3402c3f5252.html#f40)

Возвращает значение свойства `cast_shadow`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e48954cfcb89f6"></a>

### `set_lod_bias(bias: float) → void`

[visual_instance_3d.cpp, строка 393](../source/scene/c2c3402c3f5252.html#f43)

Записывает значение свойства `lod_bias`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-016eba1725c0a5"></a>

### `get_lod_bias() → float`

[visual_instance_3d.cpp, строка 399](../source/scene/c2c3402c3f5252.html#f44)

Возвращает значение свойства `lod_bias`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-54b83af01d5b84"></a>

### `set_transparency(transparency: float) → void`

[visual_instance_3d.cpp, строка 242](../source/scene/c2c3402c3f5252.html#f23)

Записывает значение свойства `transparency`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-06a7fae5b42071"></a>

### `get_transparency() → float`

[visual_instance_3d.cpp, строка 248](../source/scene/c2c3402c3f5252.html#f24)

Возвращает значение свойства `transparency`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c811d815db0c0"></a>

### `set_visibility_range_end_margin(distance: float) → void`

[visual_instance_3d.cpp, строка 282](../source/scene/c2c3402c3f5252.html#f31)

Записывает значение свойства `visibility_range_end_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dbbb963a802ceb"></a>

### `get_visibility_range_end_margin() → float`

[visual_instance_3d.cpp, строка 288](../source/scene/c2c3402c3f5252.html#f32)

Возвращает значение свойства `visibility_range_end_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80f4b4dec95d55"></a>

### `set_visibility_range_end(distance: float) → void`

[visual_instance_3d.cpp, строка 262](../source/scene/c2c3402c3f5252.html#f27)

Записывает значение свойства `visibility_range_end`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8bb2e14ef63841"></a>

### `get_visibility_range_end() → float`

[visual_instance_3d.cpp, строка 268](../source/scene/c2c3402c3f5252.html#f28)

Возвращает значение свойства `visibility_range_end`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e4a220e1168bf"></a>

### `set_visibility_range_begin_margin(distance: float) → void`

[visual_instance_3d.cpp, строка 272](../source/scene/c2c3402c3f5252.html#f29)

Записывает значение свойства `visibility_range_begin_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc37c0c25273ef"></a>

### `get_visibility_range_begin_margin() → float`

[visual_instance_3d.cpp, строка 278](../source/scene/c2c3402c3f5252.html#f30)

Возвращает значение свойства `visibility_range_begin_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35348630009fbe"></a>

### `set_visibility_range_begin(distance: float) → void`

[visual_instance_3d.cpp, строка 252](../source/scene/c2c3402c3f5252.html#f25)

Записывает значение свойства `visibility_range_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d21318e0234d57"></a>

### `get_visibility_range_begin() → float`

[visual_instance_3d.cpp, строка 258](../source/scene/c2c3402c3f5252.html#f26)

Возвращает значение свойства `visibility_range_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-691fc9efb09a45"></a>

### `set_visibility_range_fade_mode(mode: enum::GeometryInstance3D.VisibilityRangeFadeMode) → void`

[visual_instance_3d.cpp, строка 292](../source/scene/c2c3402c3f5252.html#f33)

Записывает значение свойства `visibility_range_fade_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3bcb363a74c257"></a>

### `get_visibility_range_fade_mode() → enum::GeometryInstance3D.VisibilityRangeFadeMode`

[visual_instance_3d.cpp, строка 298](../source/scene/c2c3402c3f5252.html#f34)

Возвращает значение свойства `visibility_range_fade_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4fa0182582df2d"></a>

### `set_extra_cull_margin(margin: float) → void`

[visual_instance_3d.cpp, строка 383](../source/scene/c2c3402c3f5252.html#f41)

Записывает значение свойства `extra_cull_margin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-45cc3efd5cc980"></a>

### `get_extra_cull_margin() → float`

[visual_instance_3d.cpp, строка 389](../source/scene/c2c3402c3f5252.html#f42)

Возвращает значение свойства `extra_cull_margin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ae0f1ead574d38"></a>

### `set_lightmap_texel_scale(scale: float) → void`

[visual_instance_3d.cpp, строка 436](../source/scene/c2c3402c3f5252.html#f49)

Записывает значение свойства `gi_lightmap_texel_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-239098223f2ee9"></a>

### `get_lightmap_texel_scale() → float`

[visual_instance_3d.cpp, строка 440](../source/scene/c2c3402c3f5252.html#f50)

Возвращает значение свойства `gi_lightmap_texel_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-08e27a20b9b891"></a>

### `set_lightmap_scale(scale: enum::GeometryInstance3D.LightmapScale) → void`

[visual_instance_3d.cpp, строка 445](../source/scene/c2c3402c3f5252.html#f51)

Записывает значение свойства `gi_lightmap_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6298a9da14e3f8"></a>

### `get_lightmap_scale() → enum::GeometryInstance3D.LightmapScale`

[visual_instance_3d.cpp, строка 465](../source/scene/c2c3402c3f5252.html#f52)

Возвращает значение свойства `gi_lightmap_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61c7c1eee9c7f7"></a>

### `set_gi_mode(mode: enum::GeometryInstance3D.GIMode) → void`

[visual_instance_3d.cpp, строка 479](../source/scene/c2c3402c3f5252.html#f53)

Записывает значение свойства `gi_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-da5606e6665c7a"></a>

### `get_gi_mode() → enum::GeometryInstance3D.GIMode`

[visual_instance_3d.cpp, строка 499](../source/scene/c2c3402c3f5252.html#f54)

Возвращает значение свойства `gi_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e079fe4b520dec"></a>

### `set_ignore_occlusion_culling(ignore_culling: bool) → void`

[visual_instance_3d.cpp, строка 503](../source/scene/c2c3402c3f5252.html#f55)

Записывает значение свойства `ignore_occlusion_culling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-87b3e95d4338ca"></a>

### `is_ignoring_occlusion_culling() → bool`

[visual_instance_3d.cpp, строка 508](../source/scene/c2c3402c3f5252.html#f56)

Возвращает значение свойства `ignore_occlusion_culling`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ef423189f62256"></a>

### `set_custom_aabb(aabb: AABB) → void`

[visual_instance_3d.cpp, строка 423](../source/scene/c2c3402c3f5252.html#f47)

Записывает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2e88bed7026882"></a>

### `get_custom_aabb() → AABB`

[visual_instance_3d.cpp, строка 432](../source/scene/c2c3402c3f5252.html#f48)

Возвращает значение свойства `custom_aabb`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/visual_instance_3d.cpp](../source/scene/c2c3402c3f5252.html)
