# OpenXRSpatialPlaneTrackingCapability

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialPlaneTrackingCapability.xml)

Реализация для обработки логики отслеживания пространственных объектов в плоскости объекта.

Этот класс обрабатывает расширение OpenXR для отслеживания пространственных объектов на плоскости.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-ca218b847d2b9b"></a>

### `is_supported() → bool`

[openxr_spatial_plane_tracking.cpp, строка 729](../source/modules/11a343b979f6b4.html#f46)

Возвращает `true`, если текущее устройство поддерживает отслеживание плоскости.

<a id="entry-ba5ce211f247a6"></a>

### `start_entity_discovery(spatial_context: RID, component_data: OpenXRSpatialComponentData[], next_snapshot_create: OpenXRStructureBase = null, next_snapshot_query: OpenXRStructureBase = null, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_plane_tracking.cpp, строка 723](../source/modules/11a343b979f6b4.html#f45)

Вызывает `OpenXRSpatialEntityExtension.discover_spatial_entities` и `OpenXRSpatialEntityExtension.query_snapshot` с объектами плоскости, связанными с `spatial_context`.
`component_data` — это [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md), которые необходимо обнаружить для этой возможности плоскости.
Если `next_snapshot_create` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.discover_spatial_entities`.
Если `next_snapshot_query` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.query_snapshot`.
`user_callback`, если он не равен null, вызывается с двумя параметрами, обычно дважды. Первый параметр — это [RID](type-RID.md) снимка обнаружения, а второй параметр — логическое значение, где `false` указывает, что снимок обнаружения вот-вот будет обработан, а `true` указывает, что снимок обнаружения был обработан и `component_data` содержит допустимые данные. Второй вызов пропускается, если возникла ошибка.
Возвращаемый [OpenXRFutureResult](type-OpenXRFutureResult.md) идентичен результату, возвращаемому методом `OpenXRSpatialEntityExtension.discover_spatial_entities`.

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.cpp](../source/modules/11a343b979f6b4.html)
