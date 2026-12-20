# FogMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FogMaterial.xml)

Материал, который управляет визуализацией объемного тумана, назначается [FogVolume](type-FogVolume.md).

Ресурс [Material](type-Material.md), который может использоваться [FogVolume](type-FogVolume.md) для рисования объемных эффектов.
Если вам нужны более продвинутые эффекты, используйте пользовательский [шейдер тумана](../manual/tutorials/shaders/shader_reference/fog_shader.html).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9e6d8bb962bd98"></a>

### `albedo`

Тип `Color` · Запись `set_albedo` · Чтение `get_albedo` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

[Color](type-Color.md) однократного рассеяния [FogVolume](type-FogVolume.md). Внутренне `albedo` преобразуется в однократное рассеяние, которое аддитивно смешивается с другими [FogVolume](type-FogVolume.md) и `Environment.volumetric_fog_albedo`.

<a id="entry-3e23a30e9f0ab2"></a>

### `density`

Тип `float` · Запись `set_density` · Чтение `get_density` · По умолчанию `1.0`

Плотность [FogVolume](type-FogVolume.md). Более плотные объекты более непрозрачны, но могут страдать от артефактов недостаточной выборки, которые выглядят как полосы. Отрицательные значения можно использовать для вычитания тумана из других [FogVolume](type-FogVolume.md) или глобального объемного тумана.
**Примечание:** Из-за ограниченной точности значения `density` между `-0.001` и `0.001` (исключая) действуют как `0.0`. Это не относится к `Environment.volumetric_fog_density`.

<a id="entry-e7e9e1b767eb5d"></a>

### `density_texture`

Тип `Texture3D` · Запись `set_density_texture` · Чтение `get_density_texture`

3D-текстура, которая используется для масштабирования `density` [FogVolume](type-FogVolume.md). Это может использоваться для изменения плотности тумана в [FogVolume](type-FogVolume.md) с любым видом статического узора. Для анимированных эффектов рассмотрите возможность использования пользовательского [шейдера тумана](../manual/tutorials/shaders/shader_reference/fog_shader.html).

<a id="entry-328cf3facca396"></a>

### `edge_fade`

Тип `float` · Запись `set_edge_fade` · Чтение `get_edge_fade` · По умолчанию `0.1`

Жесткость краев [FogVolume](type-FogVolume.md). Более высокое значение приведет к более мягким краям, а более низкое значение приведет к более жестким краям.

<a id="entry-9682c15fb34a58"></a>

### `emission`

Тип `Color` · Запись `set_emission` · Чтение `get_emission` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) света, излучаемого [FogVolume](type-FogVolume.md). Излучаемый свет не будет отбрасывать свет или тени на другие объекты, но может быть полезен для модуляции [Color](type-Color.md) [FogVolume](type-FogVolume.md) независимо от источников света.

<a id="entry-7985f1f6fc9cc3"></a>

### `height_falloff`

Тип `float` · Запись `set_height_falloff` · Чтение `get_height_falloff` · По умолчанию `0.0`

Скорость, с которой плотность тумана, зависящего от высоты, уменьшается по мере увеличения высоты в мировом пространстве. Высокий спад приведет к резкому переходу, а низкий спад приведет к более плавному переходу. Значение `0.0` приводит к туману однородной плотности. Порог высоты определяется высотой соответствующего [FogVolume](type-FogVolume.md).

## Дополнительные методы в дампе Windows

<a id="entry-8386e27e27d47f"></a>

### `set_density(density: float) → void`

[fog_material.cpp, строка 40](../source/scene/b2f3a8a10dafee.html#f0)

Записывает значение свойства `density`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f81bab1f6220f"></a>

### `get_density() → float`

[fog_material.cpp, строка 45](../source/scene/b2f3a8a10dafee.html#f1)

Возвращает значение свойства `density`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6317f9b7c05b13"></a>

### `set_albedo(albedo: Color) → void`

[fog_material.cpp, строка 49](../source/scene/b2f3a8a10dafee.html#f2)

Записывает значение свойства `albedo`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3f863eddfad2c9"></a>

### `get_albedo() → Color`

[fog_material.cpp, строка 54](../source/scene/b2f3a8a10dafee.html#f3)

Возвращает значение свойства `albedo`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bddc9dd9356dfc"></a>

### `set_emission(emission: Color) → void`

[fog_material.cpp, строка 58](../source/scene/b2f3a8a10dafee.html#f4)

Записывает значение свойства `emission`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94417642687852"></a>

### `get_emission() → Color`

[fog_material.cpp, строка 63](../source/scene/b2f3a8a10dafee.html#f5)

Возвращает значение свойства `emission`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e600d6f815834f"></a>

### `set_height_falloff(height_falloff: float) → void`

[fog_material.cpp, строка 67](../source/scene/b2f3a8a10dafee.html#f6)

Записывает значение свойства `height_falloff`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e3c4d9b783fd6e"></a>

### `get_height_falloff() → float`

[fog_material.cpp, строка 72](../source/scene/b2f3a8a10dafee.html#f7)

Возвращает значение свойства `height_falloff`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1dfbfab73104b9"></a>

### `set_edge_fade(edge_fade: float) → void`

[fog_material.cpp, строка 76](../source/scene/b2f3a8a10dafee.html#f8)

Записывает значение свойства `edge_fade`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3144a594dc876e"></a>

### `get_edge_fade() → float`

[fog_material.cpp, строка 81](../source/scene/b2f3a8a10dafee.html#f9)

Возвращает значение свойства `edge_fade`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-92e80a017ba63c"></a>

### `set_density_texture(density_texture: Texture3D) → void`

[fog_material.cpp, строка 85](../source/scene/b2f3a8a10dafee.html#f10)

Записывает значение свойства `density_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-436dfd015c6e1d"></a>

### `get_density_texture() → Texture3D`

[fog_material.cpp, строка 91](../source/scene/b2f3a8a10dafee.html#f11)

Возвращает значение свойства `density_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/fog_material.cpp](../source/scene/b2f3a8a10dafee.html)
