# OpenXRSpatialEntityTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRSpatialEntityTracker.xml)

Базовый класс для трекеров положения, управляемых расширениями пространственных объектов OpenXR.

Это трекеры, созданные и управляемые расширениями пространственных объектов OpenXR, которые предоставляют доступ к определённым данным, связанным с пространственными объектами OpenXR. Они всегда будут иметь тип `TRACKER_ANCHOR`.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-e57219f4679157"></a>

### `add_next(next: OpenXRStructureBase) → void`

[openxr_spatial_entities.cpp, строка 181](../source/modules/dff4e47a2b4e69.html#f15)

Добавляет новый [OpenXRStructureBase](type-OpenXRStructureBase.md) в цепочку next.
`get_next` будет возвращать этот `next` до тех пор, пока не будет снова вызван `add_next` или пока он не будет удален в `remove_next`.

<a id="entry-5be5fc308b179f"></a>

### `get_next() → OpenXRStructureBase`

[openxr_spatial_entities.cpp, строка 216](../source/modules/dff4e47a2b4e69.html#f17)

Модификаторы `const`

Получает головной узел [OpenXRStructureBase](type-OpenXRStructureBase.md) в следующей цепочке.
См. также `add_next` и `remove_next`.

<a id="entry-17ce8266d105f7"></a>

### `get_spatial_context() → RID`

[openxr_spatial_entities.cpp, строка 125](../source/modules/dff4e47a2b4e69.html#f8)

Модификаторы `const`

Получает пространственный контекст, использованный для создания этого [OpenXRSpatialEntityTracker](type-OpenXRSpatialEntityTracker.md).

<a id="entry-e5bfd26b9fc3cd"></a>

### `remove_next(next: OpenXRStructureBase) → void`

[openxr_spatial_entities.cpp, строка 193](../source/modules/dff4e47a2b4e69.html#f16)

Удаляет объект `next`, ранее добавленный в методе `add_next`, из цепочки объектов next.

<a id="entry-757eb58ae10490"></a>

### `set_spatial_context(spatial_context: RID) → void`

[openxr_spatial_entities.cpp, строка 119](../source/modules/dff4e47a2b4e69.html#f7)

Задает пространственный контекст, используемый для создания этого трекера.

## Свойства

<a id="entry-421eebea488df3"></a>

### `entity`

Тип `RID` · Запись `set_entity` · Чтение `get_entity` · По умолчанию `RID()`

Пространственный объект, связанный с этим трекером.

<a id="entry-a4ef2008f3e151"></a>

### `spatial_tracking_state`

Тип `int` · Запись `set_spatial_tracking_state` · Чтение `get_spatial_tracking_state` · Перечисление `OpenXRSpatialEntityTracker.EntityTrackingState` · По умолчанию `2`

Состояние пространственного отслеживания для этого трекера.

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_tracker_type` · Чтение `get_tracker_type` · Переопределяет `XRTracker` · Перечисление `XRServer.TrackerType` · По умолчанию `8`

Свойство унаследовано от [XRTracker](type-XRTracker.md). Здесь приведено значение для OpenXRSpatialEntityTracker.

Тип трекера.

## Сигналы

<a id="entry-fe11d9ef716e34"></a>

### `next_changed()`

Генерируется при изменении цепочки вызовов, будь то `add_next` или `remove_next`.

<a id="entry-ec601093a0b503"></a>

### `spatial_tracking_state_changed(spatial_tracking_state: int)`

Уведомляет подписчиков об изменении состояния пространственного трекинга.

## Константы и перечисления

<a id="entry-c8649faf96bcb6"></a>

### `ENTITY_TRACKING_STATE_STOPPED`

Значение `1` · Перечисление `EntityTrackingState`

Эта привязка перестала отслеживать.

<a id="entry-14bb36c212b543"></a>

### `ENTITY_TRACKING_STATE_PAUSED`

Значение `2` · Перечисление `EntityTrackingState`

Отслеживание на данный момент приостановлено.

<a id="entry-bcc9f500d70e59"></a>

### `ENTITY_TRACKING_STATE_TRACKING`

Значение `3` · Перечисление `EntityTrackingState`

Эта привязка сейчас отслеживается.

## Дополнительные методы в дампе Windows

<a id="entry-1d64feed2c6afc"></a>

### `set_entity(entity: RID) → void`

[openxr_spatial_entities.cpp, строка 129](../source/modules/dff4e47a2b4e69.html#f9)

Записывает значение свойства `entity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3e2dbf2d68384"></a>

### `get_entity() → RID`

[openxr_spatial_entities.cpp, строка 157](../source/modules/dff4e47a2b4e69.html#f10)

Возвращает значение свойства `entity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eede3e1489cb47"></a>

### `set_spatial_tracking_state(spatial_tracking_state: enum::OpenXRSpatialEntityTracker.EntityTrackingState) → void`

[openxr_spatial_entities.cpp, строка 161](../source/modules/dff4e47a2b4e69.html#f11)

Записывает значение свойства `spatial_tracking_state`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b6be2b4258d06d"></a>

### `get_spatial_tracking_state() → enum::OpenXRSpatialEntityTracker.EntityTrackingState`

[openxr_spatial_entities.cpp, строка 173](../source/modules/dff4e47a2b4e69.html#f13)

Возвращает значение свойства `spatial_tracking_state`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/openxr/extensions/spatial_entities/openxr_spatial_entities.cpp](../source/modules/dff4e47a2b4e69.html)
