# ProceduralSkyMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ProceduralSkyMaterial.xml)

Материал, определяющий простое небо для ресурса [Sky](type-Sky.md).

[ProceduralSkyMaterial](type-ProceduralSkyMaterial.md) предоставляет способ быстрого создания эффективного фона путем определения процедурных параметров для солнца, неба и земли. Небо и земля определяются основным цветом, цветом на горизонте и кривой смягчения для интерполяции между ними. Солнца описываются положением на небе, цветом и максимальным углом от солнца, на котором заканчивается кривая смягчения. Таким образом, максимальный угол определяет размер солнца на небе.
[ProceduralSkyMaterial](type-ProceduralSkyMaterial.md) поддерживает до 4 солнц, используя цвет, энергию, направление и угловое расстояние первых четырех узлов [DirectionalLight3D](type-DirectionalLight3D.md) в сцене. Это означает, что солнца определяются индивидуально свойствами соответствующих им [DirectionalLight3D](type-DirectionalLight3D.md) и глобально `sun_angle_max` и `sun_curve`.
[ProceduralSkyMaterial](type-ProceduralSkyMaterial.md) использует легкий шейдер для отрисовки неба и поэтому подходит для обновлений в реальном времени. Это делает его отличным вариантом для неба, которое простое и дешевое в вычислительном отношении, но нереалистичное. Если вам нужен более реалистичный процедурный вариант, используйте [PhysicalSkyMaterial](type-PhysicalSkyMaterial.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-f61b0d554cad43"></a>

### `energy_multiplier`

Тип `float` · Запись `set_energy_multiplier` · Чтение `get_energy_multiplier` · По умолчанию `1.0`

Множитель общей яркости неба. Более высокие значения дают более яркое небо.

<a id="entry-e1931292d9adac"></a>

### `ground_bottom_color`

Тип `Color` · Запись `set_ground_bottom_color` · Чтение `get_ground_bottom_color` · По умолчанию `Color(0.2, 0.169, 0.133, 1)`

Цвет земли внизу. Смешивается с `ground_horizon_color`.

<a id="entry-4ad5020a289e4d"></a>

### `ground_curve`

Тип `float` · Запись `set_ground_curve` · Чтение `get_ground_curve` · По умолчанию `0.02`

Насколько быстро `ground_horizon_color` переходит в `ground_bottom_color`.

<a id="entry-2adc2fa1e82f16"></a>

### `ground_energy_multiplier`

Тип `float` · Запись `set_ground_energy_multiplier` · Чтение `get_ground_energy_multiplier` · По умолчанию `1.0`

Множитель для цвета земли. Более высокое значение сделает землю ярче.

<a id="entry-0357e150b089a0"></a>

### `ground_horizon_color`

Тип `Color` · Запись `set_ground_horizon_color` · Чтение `get_ground_horizon_color` · По умолчанию `Color(0.6463, 0.6558, 0.6708, 1)`

Цвет земли на горизонте. Смешивается с `ground_bottom_color`.

<a id="entry-d01a9e8fc880f2"></a>

### `sky_cover`

Тип `Texture2D` · Запись `set_sky_cover` · Чтение `get_sky_cover`

Текстура покрытия неба для использования. Эта текстура должна использовать равнопромежуточную проекцию (похожую на [PanoramaSkyMaterial](type-PanoramaSkyMaterial.md)). Цвета текстуры будут *добавлены* к существующему цвету неба и умножены на `sky_energy_multiplier` и `sky_cover_modulate`. Это в основном подходит для отображения звезд ночью, но также может использоваться для отображения облаков днем или ночью (с нефизически точным видом).

<a id="entry-00ab41a81a5f86"></a>

### `sky_cover_modulate`

Тип `Color` · Запись `set_sky_cover_modulate` · Чтение `get_sky_cover_modulate` · По умолчанию `Color(1, 1, 1, 1)`

Оттенок, применяемый к текстуре `sky_cover`. Это можно использовать для изменения цветов или непрозрачности небесного покрова независимо от энергии неба, что полезно для перехода день/ночь или погодных условий. Действует только в том случае, если текстура определена в `sky_cover`.

<a id="entry-d0ef2064af69b2"></a>

### `sky_curve`

Тип `float` · Запись `set_sky_curve` · Чтение `get_sky_curve` · По умолчанию `0.15`

Как быстро `sky_horizon_color` переходит в `sky_top_color`.

<a id="entry-91a6302cbb53fa"></a>

### `sky_energy_multiplier`

Тип `float` · Запись `set_sky_energy_multiplier` · Чтение `get_sky_energy_multiplier` · По умолчанию `1.0`

Множитель для цвета неба. Более высокое значение сделает небо ярче.

<a id="entry-414ac441579e4d"></a>

### `sky_horizon_color`

Тип `Color` · Запись `set_sky_horizon_color` · Чтение `get_sky_horizon_color` · По умолчанию `Color(0.6463, 0.6558, 0.6708, 1)`

Цвет неба на горизонте. Смешивается с `sky_top_color`.

<a id="entry-427e2206fca2a4"></a>

### `sky_top_color`

Тип `Color` · Запись `set_sky_top_color` · Чтение `get_sky_top_color` · По умолчанию `Color(0.385, 0.454, 0.55, 1)`

Цвет неба вверху. Смешивается с `sky_horizon_color`.

<a id="entry-ce71e887d63f66"></a>

### `sun_angle_max`

Тип `float` · Запись `set_sun_angle_max` · Чтение `get_sun_angle_max` · По умолчанию `30.0`

Расстояние от центра Солнца, где оно полностью исчезает.

<a id="entry-d13d7bf7fe4100"></a>

### `sun_curve`

Тип `float` · Запись `set_sun_curve` · Чтение `get_sun_curve` · По умолчанию `0.15`

Как быстро солнце исчезает между краем солнечного диска и `sun_angle_max`.

<a id="entry-262e031d45f999"></a>

### `use_debanding`

Тип `bool` · Запись `set_use_debanding` · Чтение `get_use_debanding` · По умолчанию `true`

Если `true`, включается размытие полос. Размытие полос добавляет небольшое количество шума, что помогает уменьшить полосатость, которая появляется из-за плавных изменений цвета в небе.

## Дополнительные методы в дампе Windows

<a id="entry-226a7432f300e7"></a>

### `set_sky_top_color(color: Color) → void`

[sky_material.cpp, строка 43](../source/scene/45cab102fb2fff.html#f0)

Записывает значение свойства `sky_top_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4833e1b37a5f76"></a>

### `get_sky_top_color() → Color`

[sky_material.cpp, строка 48](../source/scene/45cab102fb2fff.html#f1)

Возвращает значение свойства `sky_top_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a776c98e06e912"></a>

### `set_sky_horizon_color(color: Color) → void`

[sky_material.cpp, строка 52](../source/scene/45cab102fb2fff.html#f2)

Записывает значение свойства `sky_horizon_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-617f3ca3a24f0a"></a>

### `get_sky_horizon_color() → Color`

[sky_material.cpp, строка 57](../source/scene/45cab102fb2fff.html#f3)

Возвращает значение свойства `sky_horizon_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f9608617594557"></a>

### `set_sky_curve(curve: float) → void`

[sky_material.cpp, строка 61](../source/scene/45cab102fb2fff.html#f4)

Записывает значение свойства `sky_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1a80ef67eab3a3"></a>

### `get_sky_curve() → float`

[sky_material.cpp, строка 68](../source/scene/45cab102fb2fff.html#f5)

Возвращает значение свойства `sky_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6815a8504634ba"></a>

### `set_sky_energy_multiplier(multiplier: float) → void`

[sky_material.cpp, строка 72](../source/scene/45cab102fb2fff.html#f6)

Записывает значение свойства `sky_energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6085dd27cdd64e"></a>

### `get_sky_energy_multiplier() → float`

[sky_material.cpp, строка 79](../source/scene/45cab102fb2fff.html#f7)

Возвращает значение свойства `sky_energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05ff795178cd3b"></a>

### `set_sky_cover(sky_cover: Texture2D) → void`

[sky_material.cpp, строка 83](../source/scene/45cab102fb2fff.html#f8)

Записывает значение свойства `sky_cover`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6da96dc956740"></a>

### `get_sky_cover() → Texture2D`

[sky_material.cpp, строка 99](../source/scene/45cab102fb2fff.html#f9)

Возвращает значение свойства `sky_cover`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c0da4d2cc80898"></a>

### `set_sky_cover_modulate(color: Color) → void`

[sky_material.cpp, строка 103](../source/scene/45cab102fb2fff.html#f10)

Записывает значение свойства `sky_cover_modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4491590b458558"></a>

### `get_sky_cover_modulate() → Color`

[sky_material.cpp, строка 108](../source/scene/45cab102fb2fff.html#f11)

Возвращает значение свойства `sky_cover_modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dd90d48f1d98cf"></a>

### `set_ground_bottom_color(color: Color) → void`

[sky_material.cpp, строка 112](../source/scene/45cab102fb2fff.html#f12)

Записывает значение свойства `ground_bottom_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e25553e9610f5"></a>

### `get_ground_bottom_color() → Color`

[sky_material.cpp, строка 117](../source/scene/45cab102fb2fff.html#f13)

Возвращает значение свойства `ground_bottom_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-142dd32a3d59b1"></a>

### `set_ground_horizon_color(color: Color) → void`

[sky_material.cpp, строка 121](../source/scene/45cab102fb2fff.html#f14)

Записывает значение свойства `ground_horizon_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-290de10583babe"></a>

### `get_ground_horizon_color() → Color`

[sky_material.cpp, строка 126](../source/scene/45cab102fb2fff.html#f15)

Возвращает значение свойства `ground_horizon_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0f853f7dc14d14"></a>

### `set_ground_curve(curve: float) → void`

[sky_material.cpp, строка 130](../source/scene/45cab102fb2fff.html#f16)

Записывает значение свойства `ground_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9593b545f5d8df"></a>

### `get_ground_curve() → float`

[sky_material.cpp, строка 137](../source/scene/45cab102fb2fff.html#f17)

Возвращает значение свойства `ground_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c28a09371175b8"></a>

### `set_ground_energy_multiplier(energy: float) → void`

[sky_material.cpp, строка 141](../source/scene/45cab102fb2fff.html#f18)

Записывает значение свойства `ground_energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3eadfe2404a4ec"></a>

### `get_ground_energy_multiplier() → float`

[sky_material.cpp, строка 147](../source/scene/45cab102fb2fff.html#f19)

Возвращает значение свойства `ground_energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e86bc2888e72a0"></a>

### `set_sun_angle_max(degrees: float) → void`

[sky_material.cpp, строка 151](../source/scene/45cab102fb2fff.html#f20)

Записывает значение свойства `sun_angle_max`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3edff0d348879b"></a>

### `get_sun_angle_max() → float`

[sky_material.cpp, строка 156](../source/scene/45cab102fb2fff.html#f21)

Возвращает значение свойства `sun_angle_max`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8862f1cc88f257"></a>

### `set_sun_curve(curve: float) → void`

[sky_material.cpp, строка 160](../source/scene/45cab102fb2fff.html#f22)

Записывает значение свойства `sun_curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e4471aa048b7a9"></a>

### `get_sun_curve() → float`

[sky_material.cpp, строка 167](../source/scene/45cab102fb2fff.html#f23)

Возвращает значение свойства `sun_curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0b3c3248d61b37"></a>

### `set_use_debanding(use_debanding: bool) → void`

[sky_material.cpp, строка 171](../source/scene/45cab102fb2fff.html#f24)

Записывает значение свойства `use_debanding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8ca8e70fc8973c"></a>

### `get_use_debanding() → bool`

[sky_material.cpp, строка 180](../source/scene/45cab102fb2fff.html#f25)

Возвращает значение свойства `use_debanding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-85c9a87d2efa93"></a>

### `set_energy_multiplier(multiplier: float) → void`

[sky_material.cpp, строка 184](../source/scene/45cab102fb2fff.html#f26)

Записывает значение свойства `energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-78b6ee79d422cb"></a>

### `get_energy_multiplier() → float`

[sky_material.cpp, строка 189](../source/scene/45cab102fb2fff.html#f27)

Возвращает значение свойства `energy_multiplier`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/sky_material.cpp](../source/scene/45cab102fb2fff.html)
