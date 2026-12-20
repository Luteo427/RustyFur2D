# OpenXRPlaneTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialEntityTracker](type-OpenXRSpatialEntityTracker.md) → [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRPlaneTracker.xml)

Инструмент отслеживания пространственных объектов для нашего расширения отслеживания плоскости пространственных объектов.

Трекер пространственных объектов для нашего расширения OpenXR для отслеживания пространственных объектов в плоскости. Эти трекеры идентифицируют объекты в нашем реальном пространстве, такие как стены, полы, столы и т. д., и сопоставляют их местоположение с нашим виртуальным пространством.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e17222c699ffc5"></a>

### `clear_mesh_data() → void`

[openxr_spatial_plane_tracking.cpp, строка 400](../source/modules/11a343b979f6b4.html#f33)

Очищает данные сетки для этого трекера. Вызывайте эту функцию только в том случае, если вы обрабатываете собственную логику обнаружения.

<a id="entry-8dde2eefc34ac6"></a>

### `get_mesh() → Mesh`

[openxr_spatial_plane_tracking.cpp, строка 436](../source/modules/11a343b979f6b4.html#f35)

Получает сетку, созданную либо на основе данных сетки, либо на основе ограничивающего размера для этой плоскости.

<a id="entry-ffadffe6d8e349"></a>

### `get_mesh_offset() → Transform3D`

[openxr_spatial_plane_tracking.cpp, строка 414](../source/modules/11a343b979f6b4.html#f34)

Модификаторы `const`

Получает преобразование, на которое нужно сместить сетку и форму столкновения относительно нашей позы для корректного отображения.

<a id="entry-1dad36ff915784"></a>

### `get_shape(thickness: float = 0.01) → Shape3D`

[openxr_spatial_plane_tracking.cpp, строка 482](../source/modules/11a343b979f6b4.html#f36)

Получает форму столкновения, построенную либо на основе данных сетки, либо на основе ограничивающего размера этой плоскости.

<a id="entry-828187b628f080"></a>

### `set_mesh_data(origin: Transform3D, vertices: PackedVector2Array, indices: PackedInt32Array = PackedInt32Array()) → void`

[openxr_spatial_plane_tracking.cpp, строка 332](../source/modules/11a343b979f6b4.html#f32)

Задает данные сетки для этой плоскости. Вызывайте эту функцию только в том случае, если вы обрабатываете собственную логику обнаружения.

## Свойства

<a id="entry-6579d7d1dfedbd"></a>

### `bounds_size`

Тип `Vector2` · Запись `set_bounds_size` · Чтение `get_bounds_size` · По умолчанию `Vector2(0, 0)`

Размеры ограничивающей плоскости. Это двумерные размеры.

<a id="entry-1572ce5826b38f"></a>

### `plane_alignment`

Тип `int` · Запись `set_plane_alignment` · Чтение `get_plane_alignment` · Перечисление `OpenXRSpatialComponentPlaneAlignmentList.PlaneAlignment` · По умолчанию `0`

Основное пространственное выравнивание этой плоскости.

<a id="entry-6db542637600e0"></a>

### `plane_label`

Тип `String` · Запись `set_plane_label` · Чтение `get_plane_label` · По умолчанию `""`

Семантическая метка для этой плоскости.

## Сигналы

<a id="entry-dc949c5b9ce62a"></a>

### `mesh_changed()`

Вызывается, когда данные сетки изменяются, и необходимо обновить экземпляр сетки и обработать коллизии.

## Дополнительные методы в дампе Windows

<a id="entry-ec5bfe61729a7f"></a>

### `set_bounds_size(bounds_size: Vector2) → void`

[openxr_spatial_plane_tracking.cpp, строка 293](../source/modules/11a343b979f6b4.html#f26)

Записывает значение свойства `bounds_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a250334d714eb"></a>

### `get_bounds_size() → Vector2`

[openxr_spatial_plane_tracking.cpp, строка 305](../source/modules/11a343b979f6b4.html#f27)

Возвращает значение свойства `bounds_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-96eef5d9c7d99e"></a>

### `set_plane_alignment(plane_alignment: enum::OpenXRSpatialComponentPlaneAlignmentList.PlaneAlignment) → void`

[openxr_spatial_plane_tracking.cpp, строка 309](../source/modules/11a343b979f6b4.html#f28)

Записывает значение свойства `plane_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-99a5ec4cd5a983"></a>

### `get_plane_alignment() → enum::OpenXRSpatialComponentPlaneAlignmentList.PlaneAlignment`

[openxr_spatial_plane_tracking.cpp, строка 315](../source/modules/11a343b979f6b4.html#f29)

Возвращает значение свойства `plane_alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8ce389ea84bc03"></a>

### `set_plane_label(plane_label: String) → void`

[openxr_spatial_plane_tracking.cpp, строка 319](../source/modules/11a343b979f6b4.html#f30)

Записывает значение свойства `plane_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-eb438a8cadb020"></a>

### `get_plane_label() → String`

[openxr_spatial_plane_tracking.cpp, строка 328](../source/modules/11a343b979f6b4.html#f31)

Возвращает значение свойства `plane_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.cpp](../source/modules/11a343b979f6b4.html)
