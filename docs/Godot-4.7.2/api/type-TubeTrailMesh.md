# TubeTrailMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TubeTrailMesh.xml)

Представляет собой прямую трубчатую [PrimitiveMesh](type-PrimitiveMesh.md) с переменной шириной.

[TubeTrailMesh](type-TubeTrailMesh.md) представляет собой прямую трубчатую сетку с переменной шириной. Трубка состоит из ряда цилиндрических секций, каждая из которых имеет одинаковую `section_length` и количество `section_rings`. `curve` выбирается по всей длине трубки, что означает, что кривая определяет радиус трубки по ее длине.
Эта примитивная сетка обычно используется для следов частиц.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Particle trails](../manual/tutorials/3d/particles/trails.html)
- [Particle systems (3D)](../manual/tutorials/3d/particles/index.html)

## Свойства

<a id="entry-92f3f209bb4f0a"></a>

### `cap_bottom`

Тип `bool` · Запись `set_cap_bottom` · Чтение `is_cap_bottom` · По умолчанию `true`

Если `true`, генерирует колпачок в нижней части трубки. Это можно установить на `false`, чтобы ускорить генерацию и рендеринг, когда колпачок никогда не виден камере.

<a id="entry-1cc562e67bc3eb"></a>

### `cap_top`

Тип `bool` · Запись `set_cap_top` · Чтение `is_cap_top` · По умолчанию `true`

Если `true`, генерирует колпачок в верхней части трубки. Это можно установить на `false`, чтобы ускорить генерацию и рендеринг, когда колпачок никогда не виден камере.

<a id="entry-7566e9fcbcbcf8"></a>

### `curve`

Тип `Curve` · Запись `set_curve` · Чтение `get_curve`

Определяет радиус трубы по ее длине. Радиус конкретного кольца сечения получается путем умножения базовой линии `radius` на значение этой кривой на заданном расстоянии. Для значений, меньших `0`, грани будут инвертированы. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-6e0d89b7538a61"></a>

### `radial_steps`

Тип `int` · Запись `set_radial_steps` · Чтение `get_radial_steps` · По умолчанию `8`

Количество сторон трубки. Например, значение `5` означает, что трубка будет пятиугольной. Более высокие значения приводят к более детализированной трубке за счет производительности.

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `0.5`

Радиус базовой линии трубы. Радиус конкретного кольца сечения получается путем умножения этого радиуса на значение `curve` на заданном расстоянии.

<a id="entry-330c000183dc34"></a>

### `section_length`

Тип `float` · Запись `set_section_length` · Чтение `get_section_length` · По умолчанию `0.2`

Длина участка трубы.

<a id="entry-446dd480a9df8f"></a>

### `section_rings`

Тип `int` · Запись `set_section_rings` · Чтение `get_section_rings` · По умолчанию `3`

Количество колец в секции. `curve` выбирается на каждом кольце для определения его радиуса. Более высокие значения приводят к более подробной трубке за счет производительности.

<a id="entry-b1a69d23a5c56e"></a>

### `sections`

Тип `int` · Запись `set_sections` · Чтение `get_sections` · По умолчанию `5`

Общее количество секций на трубке.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[primitive_meshes.cpp, строка 2392](../source/scene/aec27ee2e9fa85.html#f134)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[primitive_meshes.cpp, строка 2399](../source/scene/aec27ee2e9fa85.html#f135)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4223aae9d41247"></a>

### `set_radial_steps(radial_steps: int) → void`

[primitive_meshes.cpp, строка 2403](../source/scene/aec27ee2e9fa85.html#f136)

Записывает значение свойства `radial_steps`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e51f90b038589"></a>

### `get_radial_steps() → int`

[primitive_meshes.cpp, строка 2411](../source/scene/aec27ee2e9fa85.html#f137)

Возвращает значение свойства `radial_steps`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-91ec14bdc54109"></a>

### `set_sections(sections: int) → void`

[primitive_meshes.cpp, строка 2415](../source/scene/aec27ee2e9fa85.html#f138)

Записывает значение свойства `sections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-60b5d6b79ba570"></a>

### `get_sections() → int`

[primitive_meshes.cpp, строка 2423](../source/scene/aec27ee2e9fa85.html#f139)

Возвращает значение свойства `sections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-684853cd51e3fb"></a>

### `set_section_length(section_length: float) → void`

[primitive_meshes.cpp, строка 2427](../source/scene/aec27ee2e9fa85.html#f140)

Записывает значение свойства `section_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-41dff8767d3842"></a>

### `get_section_length() → float`

[primitive_meshes.cpp, строка 2434](../source/scene/aec27ee2e9fa85.html#f141)

Возвращает значение свойства `section_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cfe0c622215066"></a>

### `set_section_rings(section_rings: int) → void`

[primitive_meshes.cpp, строка 2438](../source/scene/aec27ee2e9fa85.html#f142)

Записывает значение свойства `section_rings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c57f2f6a906d11"></a>

### `get_section_rings() → int`

[primitive_meshes.cpp, строка 2446](../source/scene/aec27ee2e9fa85.html#f143)

Возвращает значение свойства `section_rings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5677a96a7e4f2"></a>

### `set_cap_top(cap_top: bool) → void`

[primitive_meshes.cpp, строка 2450](../source/scene/aec27ee2e9fa85.html#f144)

Записывает значение свойства `cap_top`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a087962c0b0d66"></a>

### `is_cap_top() → bool`

[primitive_meshes.cpp, строка 2458](../source/scene/aec27ee2e9fa85.html#f145)

Возвращает значение свойства `cap_top`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b00e86c5e713ce"></a>

### `set_cap_bottom(cap_bottom: bool) → void`

[primitive_meshes.cpp, строка 2462](../source/scene/aec27ee2e9fa85.html#f146)

Записывает значение свойства `cap_bottom`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e8a101966278dd"></a>

### `is_cap_bottom() → bool`

[primitive_meshes.cpp, строка 2470](../source/scene/aec27ee2e9fa85.html#f147)

Возвращает значение свойства `cap_bottom`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3633276b1e1590"></a>

### `set_curve(curve: Curve) → void`

[primitive_meshes.cpp, строка 2474](../source/scene/aec27ee2e9fa85.html#f148)

Записывает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-386196df1db96d"></a>

### `get_curve() → Curve`

[primitive_meshes.cpp, строка 2487](../source/scene/aec27ee2e9fa85.html#f149)

Возвращает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
