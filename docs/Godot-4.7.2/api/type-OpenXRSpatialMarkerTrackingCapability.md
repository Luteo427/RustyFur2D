# OpenXRSpatialMarkerTrackingCapability

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialMarkerTrackingCapability.xml)

Реализация логики отслеживания маркеров пространственных объектов.

Этот класс обрабатывает расширение пространственного объекта отслеживания маркеров OpenXR.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-5b8547272d93ee"></a>

### `do_entity_update(spatial_context: RID, component_data: OpenXRSpatialComponentData[], next_snapshot_create: OpenXRStructureBase = null, next_snapshot_query: OpenXRStructureBase = null) → void`

[openxr_spatial_marker_tracking.cpp, строка 574](../source/modules/7b64acca11b87b.html#f53)

Вызывает `OpenXRSpatialEntityExtension.update_spatial_entities` и `OpenXRSpatialEntityExtension.query_snapshot` с объектами маркеров, связанными с `spatial_context`.
`component_data` — это [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md), которые необходимо обновить для этой возможности маркера.
Если `next_snapshot_create` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.update_spatial_entities`.
Если `next_snapshot_query` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.query_snapshot`.

<a id="entry-09a63943ec1614"></a>

### `is_april_tag_supported() → bool`

[openxr_spatial_marker_tracking.cpp, строка 639](../source/modules/7b64acca11b87b.html#f57)

Возвращает `true`, если текущее устройство поддерживает отслеживание маркеров меток April.

<a id="entry-2af78136bb7f29"></a>

### `is_aruco_supported() → bool`

[openxr_spatial_marker_tracking.cpp, строка 632](../source/modules/7b64acca11b87b.html#f56)

Возвращает `true`, если текущее устройство поддерживает отслеживание маркеров Aruco.

<a id="entry-7b0eae78f3695e"></a>

### `is_micro_qrcode_supported() → bool`

[openxr_spatial_marker_tracking.cpp, строка 625](../source/modules/7b64acca11b87b.html#f55)

Возвращает `true`, если текущее устройство поддерживает отслеживание микро-QR-кодов.

<a id="entry-3e310b7c3a8ff5"></a>

### `is_qrcode_supported() → bool`

[openxr_spatial_marker_tracking.cpp, строка 614](../source/modules/7b64acca11b87b.html#f54)

Возвращает `true`, если текущее устройство поддерживает отслеживание маркеров QR-кода.

<a id="entry-ba5ce211f247a6"></a>

### `start_entity_discovery(spatial_context: RID, component_data: OpenXRSpatialComponentData[], next_snapshot_create: OpenXRStructureBase = null, next_snapshot_query: OpenXRStructureBase = null, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_marker_tracking.cpp, строка 568](../source/modules/7b64acca11b87b.html#f52)

Вызывает `OpenXRSpatialEntityExtension.discover_spatial_entities` и `OpenXRSpatialEntityExtension.query_snapshot` с объектами-маркерами, связанными с `spatial_context`.
`component_data` — это [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md), которые необходимо обнаружить для этой возможности маркера.
Если `next_snapshot_create` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.discover_spatial_entities`.
Если `next_snapshot_query` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.query_snapshot`.
`user_callback`, если он не равен null, вызывается с двумя параметрами, обычно дважды. Первый параметр — это [RID](type-RID.md) снимка обнаружения, а второй параметр — логическое значение, где `false` указывает, что снимок обнаружения вот-вот будет обработан, а `true` указывает, что снимок обнаружения был обработан и `component_data` содержит допустимые данные. Второй вызов пропускается, если возникла ошибка.
Возвращаемый [OpenXRFutureResult](type-OpenXRFutureResult.md) идентичен результату, возвращаемому методом `OpenXRSpatialEntityExtension.discover_spatial_entities`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_marker_tracking.cpp](../source/modules/7b64acca11b87b.html)
