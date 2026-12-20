# OpenXRSpatialCapabilityConfigurationPlaneTracking

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRSpatialCapabilityConfigurationBaseHeader](type-OpenXRSpatialCapabilityConfigurationBaseHeader.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialCapabilityConfigurationPlaneTracking.xml)

Заголовок конфигурации для отслеживания плоскости.

Заголовок конфигурации для отслеживания плоскости. Передайте его методу `OpenXRSpatialEntityExtension.create_spatial_context`, чтобы создать пространственный контекст с возможностями отслеживания плоскости.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-7f762b90a6bf0a"></a>

### `get_enabled_components() → PackedInt64Array`

[openxr_spatial_plane_tracking.h, строка 51](../source/modules/c6d8544b416e38.html#f0)

Модификаторы `const`

Возвращает компоненты, включенные данной конфигурацией.
**Примечание:** Действительно только после использования данной конфигурации для создания пространственного контекста.

<a id="entry-36781b0ff2d98f"></a>

### `supports_labels() → bool`

Возвращает `true`, если мы поддерживаем компонент семантической метки плоскости (действительно только после начала сеанса OpenXR). Вы можете запрашивать эти данные, используя объект данных [OpenXRSpatialComponentPlaneSemanticLabelList](type-OpenXRSpatialComponentPlaneSemanticLabelList.md).

<a id="entry-5aad3873040195"></a>

### `supports_mesh_2d() → bool`

Возвращает `true`, если мы поддерживаем компонент 2D-сетки (действительно только после начала сеанса OpenXR). Вы можете запрашивать эти данные, используя объект данных [OpenXRSpatialComponentMesh2DList](type-OpenXRSpatialComponentMesh2DList.md).

<a id="entry-fdab6afa76a3a8"></a>

### `supports_polygons() → bool`

Возвращает `true`, если мы поддерживаем компонент 2D-полигона (действительно только после начала сессии OpenXR). Вы можете запрашивать эти данные, используя объект данных [OpenXRSpatialComponentPolygon2DList](type-OpenXRSpatialComponentPolygon2DList.md).

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.cpp](../source/modules/11a343b979f6b4.html)
- [modules/openxr/extensions/spatial_entities/openxr_spatial_plane_tracking.h](../source/modules/c6d8544b416e38.html)
