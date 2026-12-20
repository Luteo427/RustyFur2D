# OpenXRRenderModelManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRRenderModelManager.xml)

Вспомогательный узел, который будет автоматически управлять отображением моделей рендеринга.

Этот вспомогательный узел будет автоматически управлять отображением моделей рендеринга. Он будет создавать новые узлы [OpenXRRenderModel](type-OpenXRRenderModel.md) при обнаружении контроллеров и других портативных устройств и удалять их при их деактивации.
**Примечание:** Если вам нужен более полный контроль над этой логикой, вы можете вызвать `OpenXRRenderModelExtension.render_model_get_all`, чтобы получить список идентификаторов активных моделей рендеринга и создать экземпляры [OpenXRRenderModel](type-OpenXRRenderModel.md) для каждого предоставленного идентификатора модели рендеринга.

core · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-e7ac653ceb4561"></a>

### `make_local_to_pose`

Тип `String` · Запись `set_make_local_to_pose` · Чтение `get_make_local_to_pose` · По умолчанию `""`

Расположите модели рендеринга локально по отношению к этой позе (это изменит положение узла-контейнера моделей рендеринга).

<a id="entry-27b9ba7da93358"></a>

### `tracker`

Тип `int` · Запись `set_tracker` · Чтение `get_tracker` · Перечисление `OpenXRRenderModelManager.RenderModelTracker` · По умолчанию `0`

Ограничивает рендеринг моделей указанным трекером. Включить: 0 = Все рендеринг моделей, 1 = Рендеринг моделей, не связанных с трекером, 2 = Рендеринг моделей, связанных с левым трекером, 3 = Рендеринг моделей, связанных с правым трекером.

## Сигналы

<a id="entry-81828bc78abb83"></a>

### `render_model_added(render_model: OpenXRRenderModel)`

Вызывается, когда узел модели рендеринга добавляется в качестве дочернего к данному узлу.

<a id="entry-f608265ee2a5fe"></a>

### `render_model_removed(render_model: OpenXRRenderModel)`

Вызывается, когда дочерний узел модели рендеринга собирается быть удален из данного узла.

## Константы и перечисления

<a id="entry-66252a69f8a440"></a>

### `RENDER_MODEL_TRACKER_ANY`

Значение `0` · Перечисление `RenderModelTracker`

Все активные модели рендеринга отображаются независимо от того, к какому трекеру они относятся.

<a id="entry-62a62480ffd9ea"></a>

### `RENDER_MODEL_TRACKER_NONE_SET`

Значение `1` · Перечисление `RenderModelTracker`

Показаны только активные модели рендеринга, не связанные ни с одним трекером, которым мы управляем.

<a id="entry-0270323341878b"></a>

### `RENDER_MODEL_TRACKER_LEFT_HAND`

Значение `2` · Перечисление `RenderModelTracker`

Показаны только активные модели рендеринга, относящиеся к левому трекеру.

<a id="entry-8b87a4441e77bc"></a>

### `RENDER_MODEL_TRACKER_RIGHT_HAND`

Значение `3` · Перечисление `RenderModelTracker`

Показаны только активные модели рендеринга, относящиеся к правому трекеру.

## Дополнительные методы в дампе Windows

<a id="entry-a3bc7040b3967a"></a>

### `get_tracker() → enum::OpenXRRenderModelManager.RenderModelTracker`

[openxr_render_model_manager.cpp, строка 273](../source/modules/0e126784984f4e.html#f9)

Возвращает значение свойства `tracker`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d341a768570b20"></a>

### `set_tracker(tracker: enum::OpenXRRenderModelManager.RenderModelTracker) → void`

[openxr_render_model_manager.cpp, строка 233](../source/modules/0e126784984f4e.html#f8)

Записывает значение свойства `tracker`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e36be1db2e68c6"></a>

### `get_make_local_to_pose() → String`

[openxr_render_model_manager.cpp, строка 289](../source/modules/0e126784984f4e.html#f11)

Возвращает значение свойства `make_local_to_pose`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4ece4113babf0b"></a>

### `set_make_local_to_pose(make_local_to_pose: String) → void`

[openxr_render_model_manager.cpp, строка 277](../source/modules/0e126784984f4e.html#f10)

Записывает значение свойства `make_local_to_pose`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/openxr/scene/openxr_render_model_manager.cpp](../source/modules/0e126784984f4e.html)
