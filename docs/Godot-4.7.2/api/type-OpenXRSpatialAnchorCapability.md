# OpenXRSpatialAnchorCapability

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialAnchorCapability.xml)

Реализация для обработки логики привязки пространственных объектов.

Это внутренний класс, который обрабатывает расширение OpenXR для пространственных сущностей-якорей.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-14dd3ed812484f"></a>

### `create_default_persistence_context(user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_anchor.cpp, строка 622](../source/modules/c1b8c64e18d735.html#f47)

Вызывает метод `create_persistence_context` с конфигурацией, которая, вероятно, будет работать с средой выполнения XR.
`user_callback` вызывается при создании контекста.

<a id="entry-4a4fca7c146882"></a>

### `create_new_anchor(transform: Transform3D, spatial_context: RID = RID(), next: OpenXRStructureBase = null) → OpenXRAnchorTracker`

[openxr_spatial_anchor.cpp, строка 970](../source/modules/c1b8c64e18d735.html#f60)

Создает новый якорь, который будет отслеживаться средой выполнения XR. Параметр `transform` должен представлять собой преобразование в локальном пространстве вашего узла [XROrigin3D](type-XROrigin3D.md). Если параметр `spatial_context` не указан, будет использоваться значение по умолчанию; для этого необходимо установить параметр `ProjectSettings.xr/openxr/extensions/spatial_entity/enable_builtin_anchor_detection`. Возвращаемый трекер будет отслеживать местоположение в случае изменения нашего опорного пространства.
Параметр `next` должен быть допустимым объектом next для цепочки `XrSpatialAnchorCreateInfoEXT`.

<a id="entry-13bc49907b71d6"></a>

### `create_persistence_context(scope: int, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_anchor.cpp, строка 644](../source/modules/c1b8c64e18d735.html#f48)

Аргумент `scope` · Перечисление `OpenXRSpatialAnchorCapability.PersistenceScope`

Создает новый контекст постоянного хранения данных.
**Примечание:** Это асинхронный метод, возвращающий объект [OpenXRFutureResult](type-OpenXRFutureResult.md), с помощью которого отслеживается статус; удаление этого объекта не отменит процесс создания. В случае успеха будет вызван `user_callback`, если он указан. Результатом этой функции является [RID](type-RID.md) нашего контекста постоянного хранения.

<a id="entry-5b8547272d93ee"></a>

### `do_entity_update(spatial_context: RID, component_data: OpenXRSpatialComponentData[], next_snapshot_create: OpenXRStructureBase = null, next_snapshot_query: OpenXRStructureBase = null) → void`

[openxr_spatial_anchor.cpp, строка 1183](../source/modules/c1b8c64e18d735.html#f66)

Вызывает `OpenXRSpatialEntityExtension.update_spatial_entities` и `OpenXRSpatialEntityExtension.query_snapshot` с сущностями-якорями, связанными с `spatial_context`.
`component_data` — это [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md), которые необходимо обновить для этой возможности якоря.
Если `next_snapshot_create` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.update_spatial_entities`.
Если `next_snapshot_query` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.query_snapshot`.

<a id="entry-63bb866fbc0c78"></a>

### `free_persistence_context(persistence_context: RID) → void`

[openxr_spatial_anchor.cpp, строка 733](../source/modules/c1b8c64e18d735.html#f53)

Освобождает контекст постоянного хранения, ранее созданный с помощью метода `create_persistence_context`.

<a id="entry-9732d6e52529b8"></a>

### `get_persistence_context_handle(persistence_context: RID) → int`

[openxr_spatial_anchor.cpp, строка 722](../source/modules/c1b8c64e18d735.html#f51)

Модификаторы `const`

Возвращает внутренний дескриптор для данного контекста сохранения данных.
**Примечание:** Для реализаций GDExtension.

<a id="entry-5865ca5b6f6bd7"></a>

### `is_persistence_scope_supported(scope: int) → bool`

[openxr_spatial_anchor.cpp, строка 606](../source/modules/c1b8c64e18d735.html#f45)

Аргумент `scope` · Перечисление `OpenXRSpatialAnchorCapability.PersistenceScope`

Возвращает `true`, если данная область сохранения поддерживается нашей возможностью пространственной привязки.
**Примечание:** Действительно только после создания экземпляра OpenXR.

<a id="entry-b67cd45ced7a61"></a>

### `is_spatial_anchor_supported() → bool`

[openxr_spatial_anchor.cpp, строка 549](../source/modules/c1b8c64e18d735.html#f42)

Возвращает `true`, если аппаратное обеспечение поддерживает пространственные привязки. Возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-df20075033bd63"></a>

### `is_spatial_persistence_supported() → bool`

[openxr_spatial_anchor.cpp, строка 553](../source/modules/c1b8c64e18d735.html#f43)

Возвращает `true`, если оборудование поддерживает постоянные пространственные привязки. Возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-1cd019eb370db3"></a>

### `persist_anchor(anchor_tracker: OpenXRAnchorTracker, persistence_context: RID = RID(), user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_anchor.cpp, строка 1058](../source/modules/c1b8c64e18d735.html#f62)

Преобразует этот якорь в постоянный. Это означает, что его местоположение будет сохранено на устройстве, и якорь будет восстановлен при следующем запуске вашего приложения. Если `persistence_context` не указан, будет использоваться значение по умолчанию; для этого необходимо установить `ProjectSettings.xr/openxr/extensions/spatial_entity/enable_builtin_anchor_detection`.
**Примечание:** Это асинхронный метод, который возвращает объект [OpenXRFutureResult](type-OpenXRFutureResult.md), с помощью которого отслеживается статус; удаление этого объекта не отменит процесс создания. В случае успеха будет вызван `user_callback`, если он указан. Значение результата этой функции — логическое значение, которое будет установлено в `true` после успешного завершения.

<a id="entry-4ae097c5df8166"></a>

### `remove_anchor(anchor_tracker: OpenXRAnchorTracker) → void`

[openxr_spatial_anchor.cpp, строка 1022](../source/modules/c1b8c64e18d735.html#f61)

Удалите якорь, созданный ранее с помощью метода `create_new_anchor`. Если этот якорь был постоянным, необходимо сначала вызвать метод `unpersist_anchor` и дождаться его обратного вызова.

<a id="entry-ba5ce211f247a6"></a>

### `start_entity_discovery(spatial_context: RID, component_data: OpenXRSpatialComponentData[], next_snapshot_create: OpenXRStructureBase = null, next_snapshot_query: OpenXRStructureBase = null, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_anchor.cpp, строка 1177](../source/modules/c1b8c64e18d735.html#f65)

Вызывает `OpenXRSpatialEntityExtension.discover_spatial_entities` и `OpenXRSpatialEntityExtension.query_snapshot` с сущностями-якорями, связанными с `spatial_context`.
`component_data` — это [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md), которые необходимо обнаружить для этой возможности якоря.
Если `next_snapshot_create` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.discover_spatial_entities`.
Если `next_snapshot_query` не равен null, передайте его параметру `next` в `OpenXRSpatialEntityExtension.query_snapshot`.
`user_callback`, если он не равен null, вызывается с двумя параметрами, обычно дважды. Первый параметр — это [RID](type-RID.md) снимка обнаружения, а второй параметр — логическое значение, где `false` указывает, что снимок обнаружения вот-вот будет обработан, а `true` указывает, что снимок обнаружения был обработан и `component_data` содержит допустимые данные. Второй вызов пропускается, если возникла ошибка.
Возвращаемый [OpenXRFutureResult](type-OpenXRFutureResult.md) идентичен результату, возвращаемому методом `OpenXRSpatialEntityExtension.discover_spatial_entities`.

<a id="entry-a0337168f8323c"></a>

### `unpersist_anchor(anchor_tracker: OpenXRAnchorTracker, persistence_context: RID = RID(), user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_anchor.cpp, строка 1143](../source/modules/c1b8c64e18d735.html#f64)

Удаляет постоянные данные из этого якоря. Среда выполнения не будет создавать якорь заново при перезапуске вашего приложения. Если `persistence_context` не указан, будет использоваться значение по умолчанию; для этого необходимо установить `ProjectSettings.xr/openxr/extensions/spatial_entity/enabled`.
**Примечание:** Это асинхронный метод, который возвращает объект [OpenXRFutureResult](type-OpenXRFutureResult.md), с помощью которого отслеживается статус; удаление этого объекта не отменит процесс создания. В случае успеха будет вызван `user_callback`, если он указан. Значение результата этой функции — логическое значение, которое будет установлено в `true` после успешного завершения.

## Константы и перечисления

<a id="entry-1388d39ee229be"></a>

### `PERSISTENCE_SCOPE_SYSTEM_MANAGED`

Значение `1` · Перечисление `PersistenceScope`

Предоставляет приложению доступ только для чтения (т.е. приложение не может изменять эту область действия) к пространственным объектам, сохраняемым и управляемым системой. Приложение может использовать UUID в компоненте сохранения данных для этой области действия, чтобы сопоставлять объекты в разных пространственных контекстах и при перезагрузке устройства.

<a id="entry-bd3dff5811685b"></a>

### `PERSISTENCE_SCOPE_LOCAL_ANCHORS`

Значение `1000781000` · Перечисление `PersistenceScope`

Операции сохранения данных и доступ к ним ограничены пространственными привязками, на одном и том же устройстве, для одного и того же пользователя и одного и того же приложения (с использованием функций `persist_anchor` и `unpersist_anchor`)

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_anchor.compat.inc](../source/modules/a2760af998e10b.html)
- [modules/openxr/extensions/spatial_entities/openxr_spatial_anchor.cpp](../source/modules/c1b8c64e18d735.html)
