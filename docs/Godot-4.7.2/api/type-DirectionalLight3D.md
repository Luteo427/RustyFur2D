# DirectionalLight3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Light3D](type-Light3D.md) → [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/DirectionalLight3D.xml)

Направленный свет с расстояния, например, от Солнца.

Направленный источник света — это тип узла [Light3D](type-Light3D.md), моделирующий бесконечное число параллельных лучей, покрывающих всю сцену. Он используется для источников света высокой интенсивности, расположенных далеко от сцены, для моделирования солнечного или лунного света.
Свет излучается в направлении -Z глобального базиса узла. Для невращающегося источника света это означает, что свет излучается вперёд, освещая переднюю сторону трёхмерной модели (см. `Vector3.FORWARD` и `Vector3.MODEL_FRONT`). Положение узла игнорируется; для определения направления света используется только базис.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [3D lights and shadows](../manual/tutorials/3d/lights_and_shadows.html#directional-light)
- [Faking global illumination](../manual/tutorials/3d/global_illumination/faking_global_illumination.html)

## Свойства

<a id="entry-22e327bbe37f16"></a>

### `directional_shadow_blend_splits`

Тип `bool` · Запись `set_blend_splits` · Чтение `is_blend_splits_enabled` · По умолчанию `false`

Если `true`, детализация теней жертвуется в обмен на более плавные переходы между разделениями. Включение разделения смешивания теней также имеет умеренные затраты производительности. Это игнорируется, когда `directional_shadow_mode` равно `SHADOW_ORTHOGONAL`.

<a id="entry-71a7b93745f06b"></a>

### `directional_shadow_fade_start`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.8`

Пропорция `directional_shadow_max_distance`, в которой тень начинает исчезать. В `directional_shadow_max_distance` тень исчезнет. Значение по умолчанию — это баланс между плавным исчезновением и видимостью тени на расстоянии. Если камера движется быстро, а `directional_shadow_max_distance` низкое, рассмотрите возможность уменьшения `directional_shadow_fade_start` ниже `0.8`, чтобы сделать переходы тени менее заметными. С другой стороны, если вы настроили `directional_shadow_max_distance` так, чтобы покрыть всю сцену, вы можете установить `directional_shadow_fade_start` на `1.0`, чтобы предотвратить исчезновение тени на расстоянии (вместо этого она внезапно обрежется).

<a id="entry-2ab34d3d9a5484"></a>

### `directional_shadow_max_distance`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `100.0`

Максимальное расстояние для разделения теней. Увеличение этого значения сделает направленные тени видимыми с большего расстояния, за счет снижения общей детализации теней и производительности (поскольку больше объектов должны быть включены в рендеринг направленных теней).

<a id="entry-bfd59c661d9135"></a>

### `directional_shadow_mode`

Тип `int` · Запись `set_shadow_mode` · Чтение `get_shadow_mode` · Перечисление `DirectionalLight3D.ShadowMode` · По умолчанию `2`

Алгоритм рендеринга тени света.

<a id="entry-7b7470f2e85540"></a>

### `directional_shadow_pancake_size`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `20.0`

Устанавливает размер направленного блина тени. Блин смещает начало усеченной пирамиды тени, чтобы обеспечить более высокое эффективное разрешение глубины для тени. Однако большой размер блина может привести к появлению артефактов в тенях крупных объектов, которые находятся близко к краю пирамиды. Уменьшение размера блина может помочь. Установка размера на `0` отключает эффект блина.

<a id="entry-5e34202bb6ca63"></a>

### `directional_shadow_split_1`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.1`

Расстояние от камеры до точки разделения тени 1. Относительно `directional_shadow_max_distance`. Используется только тогда, когда `directional_shadow_mode` равно `SHADOW_PARALLEL_2_SPLITS` или `SHADOW_PARALLEL_4_SPLITS`.

<a id="entry-795c2d5c72c993"></a>

### `directional_shadow_split_2`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.2`

Расстояние от теневого разделения 1 до разделения 2. Относительно `directional_shadow_max_distance`. Используется только когда `directional_shadow_mode` равен `SHADOW_PARALLEL_4_SPLITS`.

<a id="entry-e3d17ad1a48236"></a>

### `directional_shadow_split_3`

Тип `float` · Запись `set_param` · Чтение `get_param` · По умолчанию `0.5`

Расстояние от точки разделения тени 2 до точки разделения 3. Относительно `directional_shadow_max_distance`. Используется только тогда, когда `directional_shadow_mode` равен `SHADOW_PARALLEL_4_SPLITS`.

<a id="entry-345c980d492a5f"></a>

### `sky_mode`

Тип `int` · Запись `set_sky_mode` · Чтение `get_sky_mode` · Перечисление `DirectionalLight3D.SkyMode` · По умолчанию `0`

Виден ли этот [DirectionalLight3D](type-DirectionalLight3D.md) на небе, на сцене или и на небе, и на сцене.

## Константы и перечисления

<a id="entry-057d9ea39ad020"></a>

### `SHADOW_ORTHOGONAL`

Значение `0` · Перечисление `ShadowMode`

Визуализирует всю карту теней сцены с ортогональной точки зрения. Это самый быстрый режим направленных теней. Может привести к более размытым теням на близких объектах.

<a id="entry-5e9cd44cde2c2a"></a>

### `SHADOW_PARALLEL_2_SPLITS`

Значение `1` · Перечисление `ShadowMode`

Разделяет вид усеченной пирамиды на 2 области, каждая со своей собственной картой теней. Этот режим теней является компромиссом между `SHADOW_ORTHOGONAL` и `SHADOW_PARALLEL_4_SPLITS` с точки зрения производительности.

<a id="entry-58aef865192246"></a>

### `SHADOW_PARALLEL_4_SPLITS`

Значение `2` · Перечисление `ShadowMode`

Разделяет вид усеченной пирамиды на 4 области, каждая со своей собственной картой теней. Это самый медленный режим направленной тени.

<a id="entry-3ec73846eb1186"></a>

### `SKY_MODE_LIGHT_AND_SKY`

Значение `0` · Перечисление `SkyMode`

Делает свет видимым как при освещении сцены, так и при визуализации неба.

<a id="entry-b8eab8eff95f6e"></a>

### `SKY_MODE_LIGHT_ONLY`

Значение `1` · Перечисление `SkyMode`

Делает свет видимым только в освещении сцены (включая прямое освещение и глобальное освещение). При использовании этого режима свет не будет виден из шейдеров неба.

<a id="entry-c89333621f4afb"></a>

### `SKY_MODE_SKY_ONLY`

Значение `2` · Перечисление `SkyMode`

Делает свет видимым только для шейдеров неба. При использовании этого режима свет не будет отбрасывать свет на сцену (ни через прямое освещение, ни через глобальное освещение), но к нему можно получить доступ через шейдеры неба. Это может быть полезно, например, когда вы хотите управлять эффектами неба, не освещая сцену (например, во время ночного цикла).

## Дополнительные методы в дампе Windows

<a id="entry-66dcb2baa8c6c8"></a>

### `set_shadow_mode(mode: enum::DirectionalLight3D.ShadowMode) → void`

[light_3d.cpp, строка 531](../source/scene/302bd7c98ed3a5.html#f42)

Записывает значение свойства `directional_shadow_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-18ae7f96220bc2"></a>

### `get_shadow_mode() → enum::DirectionalLight3D.ShadowMode`

[light_3d.cpp, строка 537](../source/scene/302bd7c98ed3a5.html#f43)

Возвращает значение свойства `directional_shadow_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-06e25b0f6474e4"></a>

### `set_blend_splits(enabled: bool) → void`

[light_3d.cpp, строка 541](../source/scene/302bd7c98ed3a5.html#f44)

Записывает значение свойства `directional_shadow_blend_splits`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c1cf0c1c44d016"></a>

### `is_blend_splits_enabled() → bool`

[light_3d.cpp, строка 546](../source/scene/302bd7c98ed3a5.html#f45)

Возвращает значение свойства `directional_shadow_blend_splits`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b343f57d92270b"></a>

### `set_sky_mode(mode: enum::DirectionalLight3D.SkyMode) → void`

[light_3d.cpp, строка 550](../source/scene/302bd7c98ed3a5.html#f46)

Записывает значение свойства `sky_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3275e8c1a26ab4"></a>

### `get_sky_mode() → enum::DirectionalLight3D.SkyMode`

[light_3d.cpp, строка 555](../source/scene/302bd7c98ed3a5.html#f47)

Возвращает значение свойства `sky_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/light_3d.cpp](../source/scene/302bd7c98ed3a5.html)
