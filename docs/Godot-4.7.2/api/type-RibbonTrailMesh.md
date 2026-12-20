# RibbonTrailMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RibbonTrailMesh.xml)

Представляет собой прямую лентовидную [PrimitiveMesh](type-PrimitiveMesh.md) с переменной шириной.

[RibbonTrailMesh](type-RibbonTrailMesh.md) представляет собой прямую лентообразную сетку с переменной шириной. Лента состоит из ряда плоских или крестообразных секций, каждая из которых имеет одинаковую `section_length` и количество `section_segments`. [Member curve] выбирается по всей длине ленты, что означает, что кривая определяет размер ленты по ее длине.
Эта примитивная сетка обычно используется для следов частиц.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [3D Particle trails](../manual/tutorials/3d/particles/trails.html)
- [Particle systems (3D)](../manual/tutorials/3d/particles/index.html)

## Свойства

<a id="entry-7566e9fcbcbcf8"></a>

### `curve`

Тип `Curve` · Запись `set_curve` · Чтение `get_curve`

Определяет размер ленты по ее длине. Размер конкретного сегмента секции получается путем умножения базовой линии `size` на значение этой кривой на заданном расстоянии. Для значений, меньших `0`, грани будут инвертированы. Должна быть единицей [Curve](type-Curve.md).

<a id="entry-330c000183dc34"></a>

### `section_length`

Тип `float` · Запись `set_section_length` · Чтение `get_section_length` · По умолчанию `0.2`

Длина отрезка ленты.

<a id="entry-434fdc748ffb04"></a>

### `section_segments`

Тип `int` · Запись `set_section_segments` · Чтение `get_section_segments` · По умолчанию `3`

Количество сегментов в секции. `curve` выбирается на каждом сегменте для определения его размера. Более высокие значения приводят к более подробной ленте за счет производительности.

<a id="entry-b1a69d23a5c56e"></a>

### `sections`

Тип `int` · Запись `set_sections` · Чтение `get_sections` · По умолчанию `5`

Общее количество разделов на ленте.

<a id="entry-b3c6c9257306fe"></a>

### `shape`

Тип `int` · Запись `set_shape` · Чтение `get_shape` · Перечисление `RibbonTrailMesh.Shape` · По умолчанию `1`

Определяет форму ленты.

<a id="entry-63160582f63405"></a>

### `size`

Тип `float` · Запись `set_size` · Чтение `get_size` · По умолчанию `1.0`

Базовый размер ленты. Размер конкретного сегмента сечения получается путем умножения этого размера на значение `curve` на заданном расстоянии.

## Константы и перечисления

<a id="entry-a924d349655fe5"></a>

### `SHAPE_FLAT`

Значение `0` · Перечисление `Shape`

Придает сетке одну плоскую поверхность.

<a id="entry-7793073ce005d6"></a>

### `SHAPE_CROSS`

Значение `1` · Перечисление `Shape`

Придает сетке две перпендикулярные плоские грани, образуя крестообразную форму.

## Дополнительные методы в дампе Windows

<a id="entry-afa3cce166e4e1"></a>

### `set_size(size: float) → void`

[primitive_meshes.cpp, строка 2804](../source/scene/aec27ee2e9fa85.html#f159)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c5fac924f572a"></a>

### `get_size() → float`

[primitive_meshes.cpp, строка 2811](../source/scene/aec27ee2e9fa85.html#f160)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-91ec14bdc54109"></a>

### `set_sections(sections: int) → void`

[primitive_meshes.cpp, строка 2815](../source/scene/aec27ee2e9fa85.html#f161)

Записывает значение свойства `sections`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-60b5d6b79ba570"></a>

### `get_sections() → int`

[primitive_meshes.cpp, строка 2823](../source/scene/aec27ee2e9fa85.html#f162)

Возвращает значение свойства `sections`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-684853cd51e3fb"></a>

### `set_section_length(section_length: float) → void`

[primitive_meshes.cpp, строка 2827](../source/scene/aec27ee2e9fa85.html#f163)

Записывает значение свойства `section_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-41dff8767d3842"></a>

### `get_section_length() → float`

[primitive_meshes.cpp, строка 2834](../source/scene/aec27ee2e9fa85.html#f164)

Возвращает значение свойства `section_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-229fad3ff1d48e"></a>

### `set_section_segments(section_segments: int) → void`

[primitive_meshes.cpp, строка 2838](../source/scene/aec27ee2e9fa85.html#f165)

Записывает значение свойства `section_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-df4cc0d9932743"></a>

### `get_section_segments() → int`

[primitive_meshes.cpp, строка 2846](../source/scene/aec27ee2e9fa85.html#f166)

Возвращает значение свойства `section_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3633276b1e1590"></a>

### `set_curve(curve: Curve) → void`

[primitive_meshes.cpp, строка 2850](../source/scene/aec27ee2e9fa85.html#f167)

Записывает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-386196df1db96d"></a>

### `get_curve() → Curve`

[primitive_meshes.cpp, строка 2863](../source/scene/aec27ee2e9fa85.html#f168)

Возвращает значение свойства `curve`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ea33b8adbced87"></a>

### `set_shape(shape: enum::RibbonTrailMesh.Shape) → void`

[primitive_meshes.cpp, строка 2793](../source/scene/aec27ee2e9fa85.html#f157)

Записывает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e693065de110ae"></a>

### `get_shape() → enum::RibbonTrailMesh.Shape`

[primitive_meshes.cpp, строка 2800](../source/scene/aec27ee2e9fa85.html#f158)

Возвращает значение свойства `shape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
