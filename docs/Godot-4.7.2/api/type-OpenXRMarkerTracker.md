# OpenXRMarkerTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialEntityTracker](type-OpenXRSpatialEntityTracker.md) → [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRMarkerTracker.xml)

Инструмент отслеживания пространственных объектов для нашего расширения отслеживания маркеров пространственных объектов.

Трекер пространственных объектов для нашего расширения OpenXR для отслеживания маркеров пространственных объектов. Эти трекеры идентифицируют объекты в нашем реальном пространстве, обнаруженные визуальным маркером, таким как QR-код или код Aruco, и сопоставляют их местоположение с нашим виртуальным пространством.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-acc66b17d99e49"></a>

### `get_marker_data() → Variant`

[openxr_spatial_marker_tracking.cpp, строка 438](../source/modules/7b64acca11b87b.html#f43)

Модификаторы `const`

Возвращает данные для данного маркера. Может возвращать [String](type-String.md) или [PackedByteArray](type-PackedByteArray.md). Применимо только к маркерам на основе QR-кодов.

<a id="entry-e94f6462312037"></a>

### `set_marker_data(marker_data: Variant) → void`

[openxr_spatial_marker_tracking.cpp, строка 434](../source/modules/7b64acca11b87b.html#f42)

Задает данные для этого маркера.
**Примечание:** Это должно устанавливаться только логикой обнаружения маркеров.

## Свойства

<a id="entry-6579d7d1dfedbd"></a>

### `bounds_size`

Тип `Vector2` · Запись `set_bounds_size` · Чтение `get_bounds_size` · По умолчанию `Vector2(0, 0)`

Размер границ для этого маркера.

<a id="entry-0336d62a20fb88"></a>

### `marker_id`

Тип `int` · Запись `set_marker_id` · Чтение `get_marker_id` · По умолчанию `0`

Идентификатор маркера (ID) возвращается только для маркеров Aruco и April Tag. Для получения QR-кодов маркеров вызовите метод `get_marker_data`.

<a id="entry-7c7089d1824d17"></a>

### `marker_type`

Тип `int` · Запись `set_marker_type` · Чтение `get_marker_type` · Перечисление `OpenXRSpatialComponentMarkerList.MarkerType` · По умолчанию `0`

Тип маркера.

## Дополнительные методы в дампе Windows

<a id="entry-ec5bfe61729a7f"></a>

### `set_bounds_size(bounds_size: Vector2) → void`

[openxr_spatial_marker_tracking.cpp, строка 410](../source/modules/7b64acca11b87b.html#f36)

Записывает значение свойства `bounds_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a250334d714eb"></a>

### `get_bounds_size() → Vector2`

[openxr_spatial_marker_tracking.cpp, строка 414](../source/modules/7b64acca11b87b.html#f37)

Возвращает значение свойства `bounds_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a97a11254a5d15"></a>

### `set_marker_type(marker_type: enum::OpenXRSpatialComponentMarkerList.MarkerType) → void`

[openxr_spatial_marker_tracking.cpp, строка 418](../source/modules/7b64acca11b87b.html#f38)

Записывает значение свойства `marker_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48115eecc9ad4e"></a>

### `get_marker_type() → enum::OpenXRSpatialComponentMarkerList.MarkerType`

[openxr_spatial_marker_tracking.cpp, строка 422](../source/modules/7b64acca11b87b.html#f39)

Возвращает значение свойства `marker_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-36b7926fe0facc"></a>

### `set_marker_id(marker_id: int) → void`

[openxr_spatial_marker_tracking.cpp, строка 426](../source/modules/7b64acca11b87b.html#f40)

Записывает значение свойства `marker_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7127ca7665cee"></a>

### `get_marker_id() → int`

[openxr_spatial_marker_tracking.cpp, строка 430](../source/modules/7b64acca11b87b.html#f41)

Возвращает значение свойства `marker_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.cpp](../source/modules/7b64acca11b87b.html)
