# Light3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Light3D.xml)

Предоставляет базовый класс для различных видов световых узлов.

Light3D — это *абстрактный* базовый класс для световых узлов. Поскольку его нельзя инстанцировать, его не следует использовать напрямую. Другие типы световых узлов наследуются от него. Light3D содержит общие переменные и параметры, используемые для освещения.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [3D lights and shadows](../manual/tutorials/3d/lights_and_shadows.html)
- [Faking global illumination](../manual/tutorials/3d/global_illumination/faking_global_illumination.html)
- [Third Person Shooter (TPS) Demo](https://godotengine.org/asset-library/asset/2710)

## Методы

<a id="entry-ad96cec98f0c05"></a>

### `get_correlated_color() → Color`

[light_3d.cpp, строка 284](../source/scene/302bd7c98ed3a5.html#f31)

Модификаторы `const`

Возвращает [Color](type-Color.md) идеализированного черного тела при заданной `light_temperature`. Это значение вычисляется внутренне на основе `light_temperature`. Этот [Color](type-Color.md) умножается на `light_color` перед отправкой на [RenderingServer](type-RenderingServer.md).

<a id="entry-b83b159f2414cd"></a>

### `get_param(param: int) → float`

[light_3d.cpp, строка 55](../source/scene/302bd7c98ed3a5.html#f1)

Модификаторы `const`

Аргумент `param` · Перечисление `Light3D.Param`

Возвращает значение указанного параметра `Light3D.Param`.

<a id="entry-051ccf67684513"></a>

### `set_param(param: int, value: float) → void`

[light_3d.cpp, строка 40](../source/scene/302bd7c98ed3a5.html#f0)

Аргумент `param` · Перечисление `Light3D.Param`

Устанавливает значение указанного параметра `Light3D.Param`.

## Свойства

<a id="entry-511212fda3b335"></a>

### `distance_fade_begin`

Тип `float` · Запись `set_distance_fade_begin` · Чтение `get_distance_fade_begin` · По умолчанию `40.0` · keywords `lod_begin`

Расстояние от камеры, на котором свет начинает затухать (в 3D-единицах).
**Примечание:** Действует только для [OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md).

<a id="entry-31007e47c33780"></a>

### `distance_fade_enabled`

Тип `bool` · Запись `set_enable_distance_fade` · Чтение `is_distance_fade_enabled` · По умолчанию `false` · keywords `lod_enabled`

Если `true`, свет будет плавно затухать, когда находится далеко от активной [Camera3D](type-Camera3D.md), начиная с `distance_fade_begin`. Это действует как форма уровня детализации (LOD). Свет будет затухать через `distance_fade_begin` + `distance_fade_length`, после чего он будет отбракован и вообще не отправлен в шейдер. Используйте это, чтобы уменьшить количество активных источников света в сцене и, таким образом, повысить производительность.
**Примечание:** Эффективно только для [OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md).

<a id="entry-7767d28848545d"></a>

### `distance_fade_length`

Тип `float` · Запись `set_distance_fade_length` · Чтение `get_distance_fade_length` · По умолчанию `10.0` · keywords `lod_length`

Расстояние, на котором свет и его тень затухают. Энергия света и непрозрачность тени постепенно уменьшаются на этом расстоянии и в конце становятся полностью невидимыми.
**Примечание:** Эффективно только для [OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md).

<a id="entry-3a5df15041d102"></a>

### `distance_fade_shadow`

Тип `float` · Запись `set_distance_fade_shadow` · Чтение `get_distance_fade_shadow` · По умолчанию `50.0` · keywords `lod_shadow`

Расстояние от камеры, на котором тень света обрезается (в 3D-единицах). Установите это значение ниже, чем `distance_fade_begin` + `distance_fade_length`, чтобы еще больше повысить производительность, поскольку рендеринг тени часто обходится дороже, чем рендеринг самого света.
**Примечание:** Эффективно только для [OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md), и только когда `shadow_enabled` равно `true`.

<a id="entry-797d092f450920"></a>

### `editor_only`

Тип `bool` · Запись `set_editor_only` · Чтение `is_editor_only` · По умолчанию `false`

Если `true`, свет появляется только в редакторе и не будет виден во время выполнения. Если `true`, свет никогда не будет запечен в [LightmapGI](type-LightmapGI.md) независимо от его `light_bake_mode`.

<a id="entry-df7b8fefef8d13"></a>

### `light_angular_distance`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.0` · keywords `pcss`

Угловой размер источника света в градусах. Увеличение этого значения сделает тени мягче на больших расстояниях (также называется процентно-ближенные мягкие тени, или PCSS). Доступно только для [DirectionalLight3D](type-DirectionalLight3D.md). Для справки, Солнце от Земли составляет приблизительно `0.5`. Увеличение этого значения выше `0.0` для источников света с включенными тенями приведет к заметному снижению производительности из-за PCSS.
**Примечание:** `light_angular_distance` не зависит от `Node3D.scale` (масштаб источника света или масштаб его родителя).
**Примечание:** PCSS для направленных источников света поддерживается только в методе рендеринга Forward+, а не Mobile или Compatibility.

<a id="entry-ef943232794def"></a>

### `light_bake_mode`

Тип `int` · Запись `set_bake_mode` · Чтение `get_bake_mode` · Перечисление `Light3D.BakeMode` · По умолчанию `2` · keywords `global_illumination_mode, gi_mode`

Режим запекания света. Это повлияет на методы глобального освещения, которые влияют на рендеринг света.
**Примечание:** Режим глобального освещения сеток также повлияет на рендеринг глобального освещения. См. `GeometryInstance3D.gi_mode`.

<a id="entry-2c06363f444c2b"></a>

### `light_color`

Тип `Color` · Запись `set_color` · Чтение `get_color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет источника света в нелинейном кодировании sRGB. Цвет *overbright* может использоваться для достижения результата, эквивалентного увеличению `light_energy` источника света.

<a id="entry-4879f01ac8cb58"></a>

### `light_cull_mask`

Тип `int` · Запись `set_cull_mask` · Чтение `get_cull_mask` · По умолчанию `4294967295`

Свет будет влиять на объекты в выбранных слоях.
**Примечание:** Маска отсечения света игнорируется [VoxelGI](type-VoxelGI.md), SDFGI, [LightmapGI](type-LightmapGI.md) и объёмным туманом. Они всегда будут рендерить свет, игнорируя маску отсечения. См. также `VisualInstance3D.layers`.

<a id="entry-bb3cb9b9685162"></a>

### `light_energy`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Множитель силы света (это не физическая единица). Для [OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md) изменение этого значения изменит только интенсивность цвета света, но не радиус света.

<a id="entry-3bbc2b2965880d"></a>

### `light_indirect_energy`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Вторичный множитель, используемый с непрямым светом (отскоки света). Используется с [VoxelGI](type-VoxelGI.md) и SDFGI (см. `Environment.sdfgi_enabled`).
**Примечание:** Это свойство игнорируется, если `light_energy` равен `0.0`, так как свет вообще не будет присутствовать в шейдере GI.

<a id="entry-212581b4bb8bb3"></a>

### `light_intensity_lumens`

Тип `float` · Запись `set_param` · Чтение `get_param`

Используется позиционными источниками света ([OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md)), когда `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units` имеет значение `true`. Устанавливает интенсивность источника света, измеряемую в люменах. Люмены — это мера светового потока, представляющая собой общее количество видимого света, излучаемого источником света за единицу времени.
Для [SpotLight3D](type-SpotLight3D.md) мы предполагаем, что область за пределами видимого конуса окружена идеальным светопоглощающим материалом. Соответственно, видимая яркость области конуса не меняется по мере увеличения и уменьшения размера конуса.
Типичная бытовая лампочка может иметь яркость от 600 до 1200 люменов, свеча — около 13 люменов, а уличный фонарь — около 60 000 люменов.

<a id="entry-973835a20a4e53"></a>

### `light_intensity_lux`

Тип `float` · Запись `set_param` · Чтение `get_param`

Используется [DirectionalLight3D](type-DirectionalLight3D.md), когда `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units` имеет значение `true`. Устанавливает интенсивность источника света, измеряемую в люксах. Люкс — это мера светового потока на единицу площади, она равна одному люмену на квадратный метр. Люкс — это мера того, сколько света попадает на поверхность в данный момент времени.
В ясный солнечный день поверхность, находящаяся под прямыми солнечными лучами, может иметь освещенность приблизительно 100 000 люкс, типичная комната в доме может иметь освещенность приблизительно 50 люкс, в то время как освещенная луной земля может иметь освещенность приблизительно 0,1 люкс.

<a id="entry-816dc3ed2add6b"></a>

### `light_negative`

Тип `bool` · Запись `set_negative` · Чтение `is_negative` · По умолчанию `false`

Если `true`, эффект света обратный, затемняя области и отбрасывая яркие тени.

<a id="entry-616ac1c2c3591d"></a>

### `light_projector`

Тип `Texture2D` · Запись `set_projector` · Чтение `get_projector` · keywords `cookie, gobo`

[Texture2D](type-Texture2D.md) проецируется светом. `shadow_enabled` должен быть включен для работы проектора. Проекторы света создают видимость света, как будто он проходит через цветной, но прозрачный объект, почти как свет, проходящий через витражное стекло.
**Примечание:** В отличие от [BaseMaterial3D](type-BaseMaterial3D.md), режим фильтра которого можно настраивать для каждого материала, режим фильтра для текстур проекторов света устанавливается глобально с помощью `ProjectSettings.rendering/textures/light_projectors/filter`.
**Примечание:** Текстуры проекторов света поддерживаются только в методах рендеринга Forward+ и Mobile, но не Compatibility.

<a id="entry-55712ffe9094dd"></a>

### `light_size`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.0` · keywords `pcss`

Имитируемый размер источника света в единицах Godot, влияющий на затенение и тени. Для [OmniLight3D](type-OmniLight3D.md) и [SpotLight3D](type-SpotLight3D.md) увеличение этого значения имитирует сферический источник света, увеличивая размер бликов. Если тени включены, отображается полутень, из-за чего тени выглядят более размытыми. Для [AreaLight3D](type-AreaLight3D.md) затрагиваются только тени. Полутени имитируются с помощью мягких теней с уменьшением масштаба в процентах (PCSS), что заметно снижает производительность при значениях выше `0.0`.
**Примечание:** `light_size` не зависит от `Node3D.scale` (масштаб источника света или масштаб его родительского элемента).
**Примечание:** PCSS для позиционных источников света поддерживается только в методах рендеринга Forward+ и Mobile, а не в Compatibility.

<a id="entry-da89155c745d87"></a>

### `light_specular`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Интенсивность зеркального пятна в объектах, затронутых светом. При `0` свет становится чистым диффузным светом. Если не запекать излучение, это можно использовать для избежания нереалистичных отражений при размещении света над излучающей поверхностью.

<a id="entry-a9ebcdcfe3f522"></a>

### `light_temperature`

Тип `float` · Запись `set_temperature` · Чтение `get_temperature`

Устанавливает цветовую температуру источника света, измеряемую в градусах Кельвина. Используется для расчета коррелированной цветовой температуры, которая окрашивает `light_color`.
Температура солнца в пасмурный день составляет около 6500 Кельвинов, в ясный день — от 5500 до 6000 Кельвинов, а в ясный день на восходе или закате — около 1850 Кельвинов.

<a id="entry-2c474fa656c930"></a>

### `light_volumetric_fog_energy`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Вторичный множитель умножается на `light_energy`, затем используется с объемным туманом [Environment](type-Environment.md) (если включен). Если установлено значение `0.0`, вычисление объемного тумана будет пропущено для этого источника света, что может повысить производительность для большого количества источников света, когда включен объемный туман.
**Примечание:** Чтобы предотвратить плохое взаимодействие кратковременных динамических световых эффектов с объемным туманом, для источников света, используемых в этих эффектах, `light_volumetric_fog_energy` должно быть установлено значение `0.0`, если только `Environment.volumetric_fog_temporal_reprojection_enabled` не отключено (или если количество перепроецирования значительно не снижено).

<a id="entry-2fc634d92ed82d"></a>

### `shadow_bias`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.1`

Используется для регулировки внешнего вида тени. Слишком маленькое значение приводит к самозатенению («теневые угри»), а слишком большое значение приводит к отделению теней от отбрасывающих их («Питер-Пэннинг»). Отрегулируйте по мере необходимости.

<a id="entry-db3b600babe197"></a>

### `shadow_blur`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Размывает края тени. Может использоваться для скрытия артефактов пикселей в картах теней с низким разрешением. Высокое значение может повлиять на производительность, сделать тени зернистыми и вызвать другие нежелательные артефакты. Постарайтесь сохранить значение как можно ближе к значению по умолчанию.

<a id="entry-21fa898df8be4a"></a>

### `shadow_caster_mask`

Тип `int` · Запись `set_shadow_caster_mask` · Чтение `get_shadow_caster_mask` · По умолчанию `4294967295`

Свет будет отбрасывать тени только от объектов в выбранных слоях.

<a id="entry-b1d725a24a3284"></a>

### `shadow_enabled`

Тип `bool` · Запись `set_shadow` · Чтение `has_shadow` · По умолчанию `false`

Если `true`, свет будет отбрасывать тени в реальном времени. Это существенно снижает производительность. Включайте рендеринг теней только тогда, когда это заметно влияет на внешний вид сцены, и рассмотрите возможность использования `distance_fade_enabled`, чтобы скрыть свет, когда он находится далеко от [Camera3D](type-Camera3D.md).

<a id="entry-6ad03ed158e96d"></a>

### `shadow_normal_bias`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `2.0`

Смещает поиск в теневой карте по нормали объекта. Это можно использовать для уменьшения артефактов самозатенения без использования `shadow_bias`. На практике это значение следует настраивать вместе с `shadow_bias`, чтобы максимально уменьшить артефакты.

<a id="entry-8e488af1d48377"></a>

### `shadow_opacity`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `1.0`

Непрозрачность, используемая при рендеринге карты теней света. Значения ниже `1.0` заставляют свет проявляться сквозь тени. Это можно использовать для имитации глобального освещения с низкими затратами производительности.

<a id="entry-2bba596f9e1bac"></a>

### `shadow_reverse_cull_face`

Тип `bool` · Запись `set_shadow_reverse_cull_face` · Чтение `get_shadow_reverse_cull_face` · По умолчанию `false`

Если `true`, то отменяется отбраковка задней поверхности сетки. Это может быть полезно, когда у вас есть плоская сетка, за которой находится свет. Если вам нужно отбросить тень на обе стороны сетки, настройте сетку на использование двухсторонних теней с помощью `GeometryInstance3D.SHADOW_CASTING_SETTING_DOUBLE_SIDED`.

<a id="entry-3b0cc94bc8d80a"></a>

### `shadow_transmittance_bias`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.05`

Смещение при выборке тени для расчёта пропускания света материалом.

## Константы и перечисления

<a id="entry-6f406bd68ab934"></a>

### `PARAM_ENERGY`

Значение `0` · Перечисление `Param`

Константа для доступа к `light_energy`.

<a id="entry-e9ebdc56f85e26"></a>

### `PARAM_INDIRECT_ENERGY`

Значение `1` · Перечисление `Param`

Константа для доступа к `light_indirect_energy`.

<a id="entry-a9739d3dc700bc"></a>

### `PARAM_VOLUMETRIC_FOG_ENERGY`

Значение `2` · Перечисление `Param`

Константа для доступа к `light_volumetric_fog_energy`.

<a id="entry-205f92dffaad1b"></a>

### `PARAM_SPECULAR`

Значение `3` · Перечисление `Param`

Константа для доступа к `light_specular`.

<a id="entry-e4cb95847d1fb4"></a>

### `PARAM_RANGE`

Значение `4` · Перечисление `Param`

Константа для доступа к `OmniLight3D.omni_range` или `SpotLight3D.spot_range`.

<a id="entry-d0432fcff2ab67"></a>

### `PARAM_SIZE`

Значение `5` · Перечисление `Param`

Константа для доступа к `light_size`.

<a id="entry-8a68b81b4ef01a"></a>

### `PARAM_ATTENUATION`

Значение `6` · Перечисление `Param`

Константа для доступа к `OmniLight3D.omni_attenuation` или `SpotLight3D.spot_attenuation`.

<a id="entry-af48f39489407b"></a>

### `PARAM_SPOT_ANGLE`

Значение `7` · Перечисление `Param`

Константа для доступа к `SpotLight3D.spot_angle`.

<a id="entry-28130b1e2b417c"></a>

### `PARAM_SPOT_ATTENUATION`

Значение `8` · Перечисление `Param`

Константа для доступа к `SpotLight3D.spot_angle_attenuation`.

<a id="entry-214e4cf982922e"></a>

### `PARAM_SHADOW_MAX_DISTANCE`

Значение `9` · Перечисление `Param`

Константа для доступа к `DirectionalLight3D.directional_shadow_max_distance`.

<a id="entry-84e5e016bcb033"></a>

### `PARAM_SHADOW_SPLIT_1_OFFSET`

Значение `10` · Перечисление `Param`

Константа для доступа к `DirectionalLight3D.directional_shadow_split_1`.

<a id="entry-59379699c737d9"></a>

### `PARAM_SHADOW_SPLIT_2_OFFSET`

Значение `11` · Перечисление `Param`

Константа для доступа к `DirectionalLight3D.directional_shadow_split_2`.

<a id="entry-1ff28e0e1dc595"></a>

### `PARAM_SHADOW_SPLIT_3_OFFSET`

Значение `12` · Перечисление `Param`

Константа для доступа к `DirectionalLight3D.directional_shadow_split_3`.

<a id="entry-3229fb5f2a9e41"></a>

### `PARAM_SHADOW_FADE_START`

Значение `13` · Перечисление `Param`

Константа для доступа к `DirectionalLight3D.directional_shadow_fade_start`.

<a id="entry-395855710f2bab"></a>

### `PARAM_SHADOW_NORMAL_BIAS`

Значение `14` · Перечисление `Param`

Константа для доступа к `shadow_normal_bias`.

<a id="entry-685ff3a71f3bb5"></a>

### `PARAM_SHADOW_BIAS`

Значение `15` · Перечисление `Param`

Константа для доступа к `shadow_bias`.

<a id="entry-07c8eae4301b97"></a>

### `PARAM_SHADOW_PANCAKE_SIZE`

Значение `16` · Перечисление `Param`

Константа для доступа к `DirectionalLight3D.directional_shadow_pancake_size`.

<a id="entry-a0479d4b45e881"></a>

### `PARAM_SHADOW_OPACITY`

Значение `17` · Перечисление `Param`

Константа для доступа к `shadow_opacity`.

<a id="entry-c15dbdbc9b426b"></a>

### `PARAM_SHADOW_BLUR`

Значение `18` · Перечисление `Param`

Константа для доступа к `shadow_blur`.

<a id="entry-7519e41013a5b8"></a>

### `PARAM_TRANSMITTANCE_BIAS`

Значение `19` · Перечисление `Param`

Константа для доступа к `shadow_transmittance_bias`.

<a id="entry-2129816a522d6f"></a>

### `PARAM_INTENSITY`

Значение `20` · Перечисление `Param`

Константа для доступа к `light_intensity_lumens` и `light_intensity_lux`. Используется только когда `ProjectSettings.rendering/lights_and_shadows/use_physical_light_units` имеет значение `true`.

<a id="entry-ce22d4a8c6f733"></a>

### `PARAM_MAX`

Значение `21` · Перечисление `Param`

Представляет размер перечисления `Param`.

<a id="entry-7e1985ddd973ab"></a>

### `BAKE_DISABLED`

Значение `0` · Перечисление `BakeMode`

Свет игнорируется при запекании. Это самый быстрый режим, но свет не будет учитываться при запекании глобального освещения. Этот режим обычно следует использовать для динамических источников света, которые быстро меняются, так как эффект глобального освещения на них менее заметен.
**Примечание:** Скрытие источника света *не* влияет на запекание [LightmapGI](type-LightmapGI.md). Скрытие источника света все равно повлияет на запекание [VoxelGI](type-VoxelGI.md) и SDFGI (см. `Environment.sdfgi_enabled`).

<a id="entry-36bf1dd89ce3ef"></a>

### `BAKE_STATIC`

Значение `1` · Перечисление `BakeMode`

Light is taken into account in static baking ([VoxelGI](type-VoxelGI.md), [LightmapGI](type-LightmapGI.md), SDFGI (`Environment.sdfgi_enabled`)). The light can be moved around or modified, but its global illumination will not update in real-time.
**Note:** The light is not baked in [LightmapGI](type-LightmapGI.md) if `editor_only` is `true`.
**Note:** When using [LightmapGI](type-LightmapGI.md), both the direct and indirect light are baked. Since direct light is baked, the light doesn't display a specular lobe on static lightmapped meshes. Shadows on static lightmapped meshes will also look less detailed, but the light still casts shadows that can be displayed on dynamic objects. Since real-time light computations are skipped on static lightmapped meshes, this bake mode improves runtime performance compared to `BAKE_DYNAMIC` and `BAKE_DISABLED`.

<a id="entry-7803060dfdf3a9"></a>

### `BAKE_DYNAMIC`

Значение `2` · Перечисление `BakeMode`

Light is taken into account in dynamic baking ([VoxelGI](type-VoxelGI.md) and SDFGI (`Environment.sdfgi_enabled`)). The light can be moved around or modified with global illumination updating in real-time. The light's global illumination appearance will be slightly different compared to `BAKE_STATIC`. This has a greater performance cost compared to `BAKE_STATIC`. When using SDFGI, the update speed of dynamic lights is affected by `ProjectSettings.rendering/global_illumination/sdfgi/frames_to_update_lights`.
**Note:** When using [LightmapGI](type-LightmapGI.md), the light's indirect light is baked, but direct light and shadows remain real-time. This mode allows performing *subtle* changes to a light's color, energy, and position while still looking fairly correct. For example, you can use this to create flickering static torches that have their indirect light baked.

## Дополнительные методы в дампе Windows

<a id="entry-4aa13546183b16"></a>

### `set_editor_only(editor_only: bool) → void`

[light_3d.cpp, строка 328](../source/scene/302bd7c98ed3a5.html#f35)

Записывает значение свойства `editor_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f1054f9b936e2"></a>

### `is_editor_only() → bool`

[light_3d.cpp, строка 333](../source/scene/302bd7c98ed3a5.html#f36)

Возвращает значение свойства `editor_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b9dad0d9188996"></a>

### `set_shadow(enabled: bool) → void`

[light_3d.cpp, строка 60](../source/scene/302bd7c98ed3a5.html#f2)

Записывает значение свойства `shadow_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc89978e60bcc1"></a>

### `has_shadow() → bool`

[light_3d.cpp, строка 67](../source/scene/302bd7c98ed3a5.html#f3)

Возвращает значение свойства `shadow_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f8eb7d789ca4a6"></a>

### `set_negative(enabled: bool) → void`

[light_3d.cpp, строка 71](../source/scene/302bd7c98ed3a5.html#f4)

Записывает значение свойства `light_negative`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7fc9c1afb29081"></a>

### `is_negative() → bool`

[light_3d.cpp, строка 76](../source/scene/302bd7c98ed3a5.html#f5)

Возвращает значение свойства `light_negative`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4f92a4342c2ca7"></a>

### `set_cull_mask(cull_mask: int) → void`

[light_3d.cpp, строка 117](../source/scene/302bd7c98ed3a5.html#f14)

Записывает значение свойства `light_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6953e01013d012"></a>

### `get_cull_mask() → int`

[light_3d.cpp, строка 122](../source/scene/302bd7c98ed3a5.html#f15)

Возвращает значение свойства `light_cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0fa74f31d0dc1"></a>

### `set_enable_distance_fade(enable: bool) → void`

[light_3d.cpp, строка 80](../source/scene/302bd7c98ed3a5.html#f6)

Записывает значение свойства `distance_fade_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e781f6b5a8683"></a>

### `is_distance_fade_enabled() → bool`

[light_3d.cpp, строка 86](../source/scene/302bd7c98ed3a5.html#f7)

Возвращает значение свойства `distance_fade_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11ecc7f1a0ebff"></a>

### `set_distance_fade_begin(distance: float) → void`

[light_3d.cpp, строка 90](../source/scene/302bd7c98ed3a5.html#f8)

Записывает значение свойства `distance_fade_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-39ebc067ae52ef"></a>

### `get_distance_fade_begin() → float`

[light_3d.cpp, строка 95](../source/scene/302bd7c98ed3a5.html#f9)

Возвращает значение свойства `distance_fade_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2a466a56351c37"></a>

### `set_distance_fade_shadow(distance: float) → void`

[light_3d.cpp, строка 99](../source/scene/302bd7c98ed3a5.html#f10)

Записывает значение свойства `distance_fade_shadow`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-899c4d427f41a8"></a>

### `get_distance_fade_shadow() → float`

[light_3d.cpp, строка 104](../source/scene/302bd7c98ed3a5.html#f11)

Возвращает значение свойства `distance_fade_shadow`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-83712e2e36b5dc"></a>

### `set_distance_fade_length(distance: float) → void`

[light_3d.cpp, строка 108](../source/scene/302bd7c98ed3a5.html#f12)

Записывает значение свойства `distance_fade_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e1475f84a3c02"></a>

### `get_distance_fade_length() → float`

[light_3d.cpp, строка 113](../source/scene/302bd7c98ed3a5.html#f13)

Возвращает значение свойства `distance_fade_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5852d14330e554"></a>

### `set_color(color: Color) → void`

[light_3d.cpp, строка 126](../source/scene/302bd7c98ed3a5.html#f16)

Записывает значение свойства `light_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-465d04b33bcdb0"></a>

### `get_color() → Color`

[light_3d.cpp, строка 140](../source/scene/302bd7c98ed3a5.html#f17)

Возвращает значение свойства `light_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4e730dbd9bd040"></a>

### `set_shadow_reverse_cull_face(enable: bool) → void`

[light_3d.cpp, строка 144](../source/scene/302bd7c98ed3a5.html#f18)

Записывает значение свойства `shadow_reverse_cull_face`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c3c68bb68ec09"></a>

### `get_shadow_reverse_cull_face() → bool`

[light_3d.cpp, строка 149](../source/scene/302bd7c98ed3a5.html#f19)

Возвращает значение свойства `shadow_reverse_cull_face`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-851b3b8505c54a"></a>

### `set_shadow_caster_mask(caster_mask: int) → void`

[light_3d.cpp, строка 153](../source/scene/302bd7c98ed3a5.html#f20)

Записывает значение свойства `shadow_caster_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e95d51c9c7410"></a>

### `get_shadow_caster_mask() → int`

[light_3d.cpp, строка 158](../source/scene/302bd7c98ed3a5.html#f21)

Возвращает значение свойства `shadow_caster_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bcdbacbf7fc711"></a>

### `set_bake_mode(bake_mode: enum::Light3D.BakeMode) → void`

[light_3d.cpp, строка 203](../source/scene/302bd7c98ed3a5.html#f24)

Записывает значение свойства `light_bake_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c56fa9b1b03c2"></a>

### `get_bake_mode() → enum::Light3D.BakeMode`

[light_3d.cpp, строка 208](../source/scene/302bd7c98ed3a5.html#f25)

Возвращает значение свойства `light_bake_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c0a75e90271bd2"></a>

### `set_projector(projector: Texture2D) → void`

[light_3d.cpp, строка 212](../source/scene/302bd7c98ed3a5.html#f26)

Записывает значение свойства `light_projector`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e95b40991795c"></a>

### `get_projector() → Texture2D`

[light_3d.cpp, строка 233](../source/scene/302bd7c98ed3a5.html#f27)

Возвращает значение свойства `light_projector`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e067e452986410"></a>

### `set_temperature(temperature: float) → void`

[light_3d.cpp, строка 270](../source/scene/302bd7c98ed3a5.html#f30)

Записывает значение свойства `light_temperature`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ee1fe61d7c2ac2"></a>

### `get_temperature() → float`

[light_3d.cpp, строка 288](../source/scene/302bd7c98ed3a5.html#f32)

Возвращает значение свойства `light_temperature`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/light_3d.cpp](../source/scene/302bd7c98ed3a5.html)
- [scene/3d/light_3d.h](../source/scene/7b8f5b2139e13b.html)
