# CylinderMesh

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PrimitiveMesh](type-PrimitiveMesh.md) → [Mesh](type-Mesh.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CylinderMesh.xml)

Класс, представляющий цилиндрическую [PrimitiveMesh](type-PrimitiveMesh.md).

Класс, представляющий цилиндрическую [PrimitiveMesh](type-PrimitiveMesh.md). Этот класс можно использовать для создания конусов, установив свойства `top_radius` или `bottom_radius` на `0.0`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-784bad62473e70"></a>

### `bottom_radius`

Тип `float` · Запись `set_bottom_radius` · Чтение `get_bottom_radius` · По умолчанию `0.5`

Нижний радиус цилиндра. Если задано значение `0.0`, нижние грани не будут созданы, что приведет к конической форме. См. также `cap_bottom`.

<a id="entry-92f3f209bb4f0a"></a>

### `cap_bottom`

Тип `bool` · Запись `set_cap_bottom` · Чтение `is_cap_bottom` · По умолчанию `true`

Если `true`, генерирует колпачок в нижней части цилиндра. Это можно установить на `false`, чтобы ускорить генерацию и рендеринг, когда колпачок никогда не виден камере. См. также `bottom_radius`.
**Примечание:** Если `bottom_radius` равен `0.0`, генерация колпачка всегда пропускается, даже если `cap_bottom` равен `true`.

<a id="entry-1cc562e67bc3eb"></a>

### `cap_top`

Тип `bool` · Запись `set_cap_top` · Чтение `is_cap_top` · По умолчанию `true`

Если `true`, генерирует колпачок в верхней части цилиндра. Это можно установить на `false`, чтобы ускорить генерацию и рендеринг, когда колпачок никогда не виден камере. См. также `top_radius`.
**Примечание:** Если `top_radius` равен `0.0`, генерация колпачка всегда пропускается, даже если `cap_top` равен `true`.

<a id="entry-9bd173d2272e61"></a>

### `height`

Тип `float` · Запись `set_height` · Чтение `get_height` · По умолчанию `2.0`

Полная высота цилиндра.

<a id="entry-cefad8b95f0524"></a>

### `radial_segments`

Тип `int` · Запись `set_radial_segments` · Чтение `get_radial_segments` · По умолчанию `64`

Количество радиальных сегментов на цилиндре. Более высокие значения приводят к более детализированному цилиндру/конусу за счет производительности.

<a id="entry-c6025701d2067c"></a>

### `rings`

Тип `int` · Запись `set_rings` · Чтение `get_rings` · По умолчанию `4`

Количество колец ребер по высоте цилиндра. Изменение `rings` не оказывает визуального воздействия, если только для изменения данных вершин не используется шейдер или инструмент процедурной сетки. Более высокие значения приводят к большему количеству подразделений, что может быть использовано для создания более плавных эффектов с помощью шейдеров или инструментов процедурной сетки (за счет производительности). Если данные вершин не изменяются с помощью шейдера или инструмента процедурной сетки, `rings` следует оставить на значении по умолчанию.

<a id="entry-1f9b58ba64a799"></a>

### `top_radius`

Тип `float` · Запись `set_top_radius` · Чтение `get_top_radius` · По умолчанию `0.5`

Верхний радиус цилиндра. Если задано значение `0.0`, верхние грани не будут созданы, что приведет к конической форме. См. также `cap_top`.

## Дополнительные методы в дампе Windows

<a id="entry-f9b9384542f84a"></a>

### `set_top_radius(radius: float) → void`

[primitive_meshes.cpp, строка 1305](../source/scene/aec27ee2e9fa85.html#f63)

Записывает значение свойства `top_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5730bfc3905887"></a>

### `get_top_radius() → float`

[primitive_meshes.cpp, строка 1315](../source/scene/aec27ee2e9fa85.html#f64)

Возвращает значение свойства `top_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5d45e23561c1e1"></a>

### `set_bottom_radius(radius: float) → void`

[primitive_meshes.cpp, строка 1319](../source/scene/aec27ee2e9fa85.html#f65)

Записывает значение свойства `bottom_radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-17af6fcd0212f2"></a>

### `get_bottom_radius() → float`

[primitive_meshes.cpp, строка 1329](../source/scene/aec27ee2e9fa85.html#f66)

Возвращает значение свойства `bottom_radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f11185f84189e6"></a>

### `set_height(height: float) → void`

[primitive_meshes.cpp, строка 1333](../source/scene/aec27ee2e9fa85.html#f67)

Записывает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e795c379b39894"></a>

### `get_height() → float`

[primitive_meshes.cpp, строка 1343](../source/scene/aec27ee2e9fa85.html#f68)

Возвращает значение свойства `height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-134c690b8f1161"></a>

### `set_radial_segments(segments: int) → void`

[primitive_meshes.cpp, строка 1347](../source/scene/aec27ee2e9fa85.html#f69)

Записывает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb33abcb8e8312"></a>

### `get_radial_segments() → int`

[primitive_meshes.cpp, строка 1356](../source/scene/aec27ee2e9fa85.html#f70)

Возвращает значение свойства `radial_segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3742be3565859"></a>

### `set_rings(rings: int) → void`

[primitive_meshes.cpp, строка 1360](../source/scene/aec27ee2e9fa85.html#f71)

Записывает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1c6885a560eeb"></a>

### `get_rings() → int`

[primitive_meshes.cpp, строка 1370](../source/scene/aec27ee2e9fa85.html#f72)

Возвращает значение свойства `rings`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5677a96a7e4f2"></a>

### `set_cap_top(cap_top: bool) → void`

[primitive_meshes.cpp, строка 1374](../source/scene/aec27ee2e9fa85.html#f73)

Записывает значение свойства `cap_top`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a087962c0b0d66"></a>

### `is_cap_top() → bool`

[primitive_meshes.cpp, строка 1383](../source/scene/aec27ee2e9fa85.html#f74)

Возвращает значение свойства `cap_top`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b00e86c5e713ce"></a>

### `set_cap_bottom(cap_bottom: bool) → void`

[primitive_meshes.cpp, строка 1387](../source/scene/aec27ee2e9fa85.html#f75)

Записывает значение свойства `cap_bottom`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e8a101966278dd"></a>

### `is_cap_bottom() → bool`

[primitive_meshes.cpp, строка 1396](../source/scene/aec27ee2e9fa85.html#f76)

Возвращает значение свойства `cap_bottom`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/primitive_meshes.cpp](../source/scene/aec27ee2e9fa85.html)
