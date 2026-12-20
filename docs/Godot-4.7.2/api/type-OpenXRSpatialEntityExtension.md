# OpenXRSpatialEntityExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialEntityExtension.xml)

Расширение OpenXR, обрабатывающее пространственные объекты.

Расширение OpenXR, которое обрабатывает пространственные объекты и, при включении, позволяет запрашивать информацию о них. Это расширение также будет автоматически управлять объектами [XRTracker](type-XRTracker.md) для статических объектов.

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-797abd29d97bcd"></a>

### `add_spatial_entity(spatial_context: RID, entity_id: int, entity: int) → RID`

[openxr_spatial_entity_extension.cpp, строка 1161](../source/modules/57a2f47e3fc3a4.html#f48)

Регистрирует объект, созданный непосредственно в среде выполнения OpenXR.

<a id="entry-9040e12746c7c2"></a>

### `create_spatial_context(capability_configurations: OpenXRSpatialCapabilityConfigurationBaseHeader[], next: OpenXRStructureBase = null, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_entity_extension.cpp, строка 372](../source/modules/57a2f47e3fc3a4.html#f15)

Создаёт новый пространственный контекст, который обрабатывает сущности для предоставленных конфигураций возможностей. `capability_configurations` — это массив [OpenXRSpatialCapabilityConfigurationBaseHeader](type-OpenXRSpatialCapabilityConfigurationBaseHeader.md) с необходимыми данными конфигурации возможностей.`next` — необязательный параметр, который может содержать дополнительную информацию для создания нашего пространственного контекста.**Примечание:** Это асинхронный метод, который возвращает объект [OpenXRFutureResult](type-OpenXRFutureResult.md), с помощью которого отслеживается статус; удаление этого объекта не отменит процесс создания. В случае успеха будет вызван `user_callback`, если он указан. Результатом этой функции является [RID](type-RID.md) нашего пространственного контекста.

<a id="entry-add8d70710fac9"></a>

### `discover_spatial_entities(spatial_context: RID, component_types: PackedInt64Array, next: OpenXRStructureBase = null, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_entity_extension.cpp, строка 518](../source/modules/57a2f47e3fc3a4.html#f22)

Запускает новый запрос обнаружения, который соберёт все объекты, отслеживаемые параметром `spatial_context`, имеющие хотя бы один из типов компонентов, указанных в `component_types`.`next` — необязательный параметр, который может содержать дополнительную информацию для выполнения запроса обнаружения.**Примечание:** Это асинхронный метод, возвращающий объект [OpenXRFutureResult](type-OpenXRFutureResult.md), с помощью которого отслеживается статус; удаление этого объекта не отменит процесс обнаружения. В случае успеха будет вызван `user_callback`, если он указан. Результатом этой функции является [RID](type-RID.md) для нашего снимка.

<a id="entry-6dac7ff7e43c46"></a>

### `discover_spatial_entities_with_component_data(spatial_context: RID, component_data: OpenXRSpatialComponentData[], next: OpenXRStructureBase = null, user_callback: Callable = Callable()) → OpenXRFutureResult`

[openxr_spatial_entity_extension.cpp, строка 497](../source/modules/57a2f47e3fc3a4.html#f21)

Вспомогательный метод, когда у вызывающей стороны есть только массив [OpenXRSpatialComponentData](type-OpenXRSpatialComponentData.md), и ей необходимо обнаружить пространственные объекты.

<a id="entry-32ebfc167c6df6"></a>

### `find_spatial_entity(entity_id: int) → RID`

[openxr_spatial_entity_extension.cpp, строка 1141](../source/modules/57a2f47e3fc3a4.html#f46)

Возвращает [RID](type-RID.md) для указанного идентификатора пространственного объекта.

<a id="entry-179da184faeb6e"></a>

### `free_spatial_context(spatial_context: RID) → void`

[openxr_spatial_entity_extension.cpp, строка 462](../source/modules/57a2f47e3fc3a4.html#f18)

Освобождает пространственный контекст, созданный ранее при вызове `create_spatial_context`. Если создание пространственного контекста продолжается, асинхронный процесс отменяется.

<a id="entry-fe1eb0352106e7"></a>

### `free_spatial_entity(entity: RID) → void`

[openxr_spatial_entity_extension.cpp, строка 1222](../source/modules/57a2f47e3fc3a4.html#f55)

Освобождает объект, созданный ранее, при вызове метода `add_spatial_entity` или `make_spatial_entity`.

<a id="entry-96e2035dd25b0a"></a>

### `free_spatial_snapshot(spatial_snapshot: RID) → void`

[openxr_spatial_entity_extension.cpp, строка 696](../source/modules/57a2f47e3fc3a4.html#f27)

Освобождает пространственный снимок, созданный ранее при вызове `discover_spatial_entities`. Если создание пространственного снимка продолжается, асинхронный процесс отменяется.

<a id="entry-3a733b780fc942"></a>

### `get_float_buffer(spatial_snapshot: RID, buffer_id: int) → PackedFloat32Array`

[openxr_spatial_entity_extension.cpp, строка 947](../source/modules/57a2f47e3fc3a4.html#f36)

Модификаторы `const`

Возвращает буфер с числами с плавающей запятой из буфера, полученного при создании снимка.

<a id="entry-44bd25cd3066a6"></a>

### `get_spatial_context_handle(spatial_context: RID) → int`

[openxr_spatial_entity_extension.cpp, строка 482](../source/modules/57a2f47e3fc3a4.html#f19)

Модификаторы `const`

Возвращает дескриптор пространственного контекста OpenXR для этого снимка.
**Примечание:** Этот метод предназначен для использования в расширениях GDExtensions, реализующих обработчики возможностей пространственных объектов.

<a id="entry-566be79577bf12"></a>

### `get_spatial_context_ready(spatial_context: RID) → bool`

[openxr_spatial_entity_extension.cpp, строка 455](../source/modules/57a2f47e3fc3a4.html#f17)

Модификаторы `const`

Возвращает `true`, если создание пространственного контекста закончено, и он готов к использованию.

<a id="entry-b6c8ff1fdc9126"></a>

### `get_spatial_entity_context(entity: RID) → RID`

[openxr_spatial_entity_extension.cpp, строка 1215](../source/modules/57a2f47e3fc3a4.html#f54)

Модификаторы `const`

Возвращает пространственный контекст для этого объекта.

<a id="entry-ef5a8fba88cd36"></a>

### `get_spatial_entity_id(entity: RID) → int`

[openxr_spatial_entity_extension.cpp, строка 1204](../source/modules/57a2f47e3fc3a4.html#f52)

Модификаторы `const`

Возвращает внутренний `XrSpatialEntityIdEXT`, связанный с этим объектом.

<a id="entry-55c5eb820f0c38"></a>

### `get_spatial_snapshot_context(spatial_snapshot: RID) → RID`

[openxr_spatial_entity_extension.cpp, строка 723](../source/modules/57a2f47e3fc3a4.html#f29)

Модификаторы `const`

Возвращает пространственный контекст, связанный с этим пространственным снимком.

<a id="entry-49029fbff622ce"></a>

### `get_spatial_snapshot_handle(spatial_snapshot: RID) → int`

[openxr_spatial_entity_extension.cpp, строка 716](../source/modules/57a2f47e3fc3a4.html#f28)

Модификаторы `const`

Возвращает дескриптор пространственного снимка OpenXR для этого снимка.
**Примечание:** Этот метод предназначен для использования в расширениях GDExtensions, реализующих обработчики возможностей пространственных объектов.

<a id="entry-6683ff6785fe0c"></a>

### `get_string(spatial_snapshot: RID, buffer_id: int) → String`

[openxr_spatial_entity_extension.cpp, строка 820](../source/modules/57a2f47e3fc3a4.html#f32)

Модификаторы `const`

Возвращает строку из буфера, полученную при создании снимка.

<a id="entry-dd6d70a5c32b98"></a>

### `get_uint8_buffer(spatial_snapshot: RID, buffer_id: int) → PackedByteArray`

[openxr_spatial_entity_extension.cpp, строка 854](../source/modules/57a2f47e3fc3a4.html#f33)

Модификаторы `const`

Возвращает буфер с 8-битными целыми числами из буфера, полученного при создании снимка.

<a id="entry-1e71e16f8d373c"></a>

### `get_uint16_buffer(spatial_snapshot: RID, buffer_id: int) → PackedInt32Array`

[openxr_spatial_entity_extension.cpp, строка 885](../source/modules/57a2f47e3fc3a4.html#f34)

Модификаторы `const`

Возвращает буфер с 16-битными целыми числами из буфера, полученного при создании снимка.

<a id="entry-8a629b96068dc1"></a>

### `get_uint32_buffer(spatial_snapshot: RID, buffer_id: int) → PackedInt32Array`

[openxr_spatial_entity_extension.cpp, строка 916](../source/modules/57a2f47e3fc3a4.html#f35)

Модификаторы `const`

Возвращает буфер с 32-битными целыми числами из буфера, полученного при создании снимка.

<a id="entry-e8f2659d902ae6"></a>

### `get_vector2_buffer(spatial_snapshot: RID, buffer_id: int) → PackedVector2Array`

[openxr_spatial_entity_extension.cpp, строка 978](../source/modules/57a2f47e3fc3a4.html#f37)

Модификаторы `const`

Возвращает буфер с записями [Vector2](type-Vector2.md) из буфера, полученного при создании снимка.

<a id="entry-5db428b0cafc94"></a>

### `get_vector3_buffer(spatial_snapshot: RID, buffer_id: int) → PackedVector3Array`

[openxr_spatial_entity_extension.cpp, строка 1028](../source/modules/57a2f47e3fc3a4.html#f38)

Модификаторы `const`

Возвращает буфер с записями [Vector3](type-Vector3.md) из буфера, полученного при создании снимка.

<a id="entry-ace3f8003e25ad"></a>

### `make_spatial_entity(spatial_context: RID, entity_id: int) → RID`

[openxr_spatial_entity_extension.cpp, строка 1178](../source/modules/57a2f47e3fc3a4.html#f50)

Создаёт новый объект для `entity_id`. `spatial_context` должен соответствовать контексту, в котором объект был обнаружен.

<a id="entry-3f241b0092d950"></a>

### `query_snapshot(spatial_snapshot: RID, component_data: OpenXRSpatialComponentData[], next: OpenXRStructureBase = null) → bool`

[openxr_spatial_entity_extension.cpp, строка 735](../source/modules/57a2f47e3fc3a4.html#f31)

Выполняет запрос к данным снимка. Это позволит найти все сущности в снимке, содержащие все запрошенные компоненты в `component_data`. Затем объекты, хранящиеся в `component_data`, будут заполнены запрошенными данными. `component_data` всегда должен содержать объект [OpenXRSpatialQueryResultData](type-OpenXRSpatialQueryResultData.md) в качестве первой записи.
`next` — необязательный параметр, который может содержать дополнительную информацию, передаваемую при установке условий запроса.

<a id="entry-c376d440fc0715"></a>

### `supports_capability(capability: int) → bool`

[openxr_spatial_entity_extension.cpp, строка 313](../source/modules/57a2f47e3fc3a4.html#f10)

Аргумент `capability` · Перечисление `OpenXRSpatialEntityExtension.Capability`

Возвращает `true`, если пространственный объект `capability` поддерживается используемым оборудованием.

<a id="entry-17882b26db428f"></a>

### `supports_component_type(capability: int, component_type: int) → bool`

[openxr_spatial_entity_extension.cpp, строка 325](../source/modules/57a2f47e3fc3a4.html#f12)

Аргумент `capability` · Перечисление `OpenXRSpatialEntityExtension.Capability`

Аргумент `component_type` · Перечисление `OpenXRSpatialEntityExtension.ComponentType`

Возвращает `true`, если `capability` поддерживает `component_type`.

<a id="entry-d9c0530bade325"></a>

### `update_spatial_entities(spatial_context: RID, entities: RID[], component_types: PackedInt64Array, next: OpenXRStructureBase = null) → RID`

[openxr_spatial_entity_extension.cpp, строка 619](../source/modules/57a2f47e3fc3a4.html#f25)

Создаёт снимок состояния ограниченного числа объектов. Это НЕ асинхронный метод, и снимок будет возвращён немедленно.

## Сигналы

<a id="entry-bc4f7dd6204ee8"></a>

### `spatial_discovery_recommended(spatial_context: RID)`

Появляется, когда OpenXR рекомендует выполнить запрос на обнаружение, поскольку объекты, управляемые этим пространственным контекстом (вероятно), изменились.

## Константы и перечисления

<a id="entry-96dd1f613be895"></a>

### `CAPABILITY_PLANE_TRACKING`

Значение `1000741000` · Перечисление `Capability`

Возможность отслеживания плоскости.

<a id="entry-60c789fde6e9fa"></a>

### `CAPABILITY_MARKER_TRACKING_QR_CODE`

Значение `1000743000` · Перечисление `Capability`

Возможность отслеживания маркеров на основе QR-кода.

<a id="entry-9cc5b7a0c785c1"></a>

### `CAPABILITY_MARKER_TRACKING_MICRO_QR_CODE`

Значение `1000743001` · Перечисление `Capability`

Возможность отслеживания местоположения с помощью микро-QR-кодов.

<a id="entry-2a8d3894cfa45e"></a>

### `CAPABILITY_MARKER_TRACKING_ARUCO_MARKER`

Значение `1000743002` · Перечисление `Capability`

Возможность отслеживания маркеров на основе технологии Aruco.

<a id="entry-331d9a8a284292"></a>

### `CAPABILITY_MARKER_TRACKING_APRIL_TAG`

Значение `1000743003` · Перечисление `Capability`

Возможность отслеживания местоположения с помощью апрельских тегов.

<a id="entry-c7ba753b163740"></a>

### `CAPABILITY_ANCHOR`

Значение `1000762000` · Перечисление `Capability`

Возможность привязки.

<a id="entry-5477fb13ae3da2"></a>

### `COMPONENT_TYPE_BOUNDED_2D`

Значение `1` · Перечисление `ComponentType`

Компонент, предоставляющий двумерные границы для пространственного объекта. Соответствующая структура списка: `XrSpatialComponentBounded2DListEXT`; соответствующая структура данных: `XrSpatialBounded2DDataEXT`.

<a id="entry-50c7224aff6b8a"></a>

### `COMPONENT_TYPE_BOUNDED_3D`

Значение `2` · Перечисление `ComponentType`

Компонент, предоставляющий трёхмерные границы для пространственного объекта. Соответствующая структура списка: `XrSpatialComponentBounded2DListEXT`; соответствующая структура данных: `XrBoxf`.

<a id="entry-be408b42345796"></a>

### `COMPONENT_TYPE_PARENT`

Значение `3` · Перечисление `ComponentType`

Компонент, предоставляющий XrSpatialEntityIdEXT родительского элемента для пространственной сущности. Соответствующая структура списка: `XrSpatialComponentParentListEXT`; соответствующая структура данных: `XrSpatialEntityIdEXT`.

<a id="entry-036d62c355113e"></a>

### `COMPONENT_TYPE_MESH_3D`

Значение `4` · Перечисление `ComponentType`

Компонент, предоставляющий трёхмерную-сетку для пространственного объекта. Соответствующая структура списка: `XrSpatialComponentMesh3DListEXT`; соответствующая структура данных: `XrSpatialMeshDataEXT`.

<a id="entry-bd60dee7ca145b"></a>

### `COMPONENT_TYPE_PLANE_ALIGNMENT`

Значение `1000741000` · Перечисление `ComponentType`

Компонент, предоставляющий перечисление выравнивания плоскости для пространственного объекта. Соответствующая структура списка — `XrSpatialComponentPlaneAlignmentListEXT`; соответствующая структура данных — `XrSpatialPlaneAlignmentEXT` (добавлена расширением `XR_EXT_spatial_plane_tracking`).

<a id="entry-6d746204e0f1db"></a>

### `COMPONENT_TYPE_MESH_2D`

Значение `1000741001` · Перечисление `ComponentType`

Компонент, предоставляющий двумерную сетку для пространственного объекта. Соответствующая структура списка: `XrSpatialComponentMesh2DListEXT`; соответствующая структура данных: `XrSpatialMeshDataEXT` (добавлена расширением `XR_EXT_spatial_plane_tracking`).

<a id="entry-f04347b013c68c"></a>

### `COMPONENT_TYPE_POLYGON_2D`

Значение `1000741002` · Перечисление `ComponentType`

Компонент, предоставляющий двумерный полигон границы для пространственного объекта. Соответствующая структура списка — `XrSpatialComponentPolygon2DListEXT`; соответствующая структура данных — `XrSpatialPolygon2DDataEXT` (добавлена расширением `XR_EXT_spatial_plane_tracking`).

<a id="entry-6fdca1712bf558"></a>

### `COMPONENT_TYPE_PLANE_SEMANTIC_LABEL`

Значение `1000741003` · Перечисление `ComponentType`

Компонент, предоставляющий семантическую метку для плоскости. Соответствующая структура списка: `XrSpatialComponentPlaneSemanticLabelListEXT`; соответствующая структура данных: `XrSpatialPlaneSemanticLabelEXT` (добавлена расширением `XR_EXT_spatial_plane_tracking`).

<a id="entry-631333038da1fe"></a>

### `COMPONENT_TYPE_MARKER`

Значение `1000743000` · Перечисление `ComponentType`

Компонент, описывающий тип маркера, его идентификатор и местоположение. Соответствующая структура списка — `XrSpatialComponentMarkerListEXT`; соответствующая структура данных — `XrSpatialMarkerDataEXT` (добавлена расширением `XR_EXT_spatial_marker_tracking`).

<a id="entry-18ef9789af0995"></a>

### `COMPONENT_TYPE_ANCHOR`

Значение `1000762000` · Перечисление `ComponentType`

Компонент, предоставляющий местоположение для привязки. Соответствующая структура списка — `XrSpatialComponentAnchorListEXT`; соответствующая структура данных — `XrPosef` (добавлена расширением `XR_EXT_spatial_anchor`).

<a id="entry-1d2203169f84fc"></a>

### `COMPONENT_TYPE_PERSISTENCE`

Значение `1000763000` · Перечисление `ComponentType`

Компонент, предоставляющий сохранённый UUID для пространственного объекта. Соответствующая структура списка — `XrSpatialComponentPersistenceListEXT; соответствующая структура данных — `XrSpatialPersistenceDataEXT` (добавлена расширением `XR_EXT_spatial_persistence`).

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entity_extension.cpp](../source/modules/57a2f47e3fc3a4.html)
