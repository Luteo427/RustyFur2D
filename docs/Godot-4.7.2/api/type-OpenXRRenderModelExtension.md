# OpenXRRenderModelExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [OpenXRExtensionWrapper](type-OpenXRExtensionWrapper.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRRenderModelExtension.xml)

Этот класс реализует расширение модели рендеринга OpenXR.

Этот класс реализует расширение модели рендеринга OpenXR. Если оно включено, оно будет поддерживать список активных моделей рендеринга и предоставлять интерфейс к данным модели рендеринга.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-72512ad9488722"></a>

### `is_active() → bool`

[openxr_render_model_extension.cpp, строка 251](../source/modules/ce9722dc816cff.html#f11)

Модификаторы `const`

Возвращает `true`, если расширение модели рендеринга OpenXR поддерживается и включено.
**Примечание:** Возвращает допустимое значение только после инициализации OpenXR.

<a id="entry-86614ed010a8a0"></a>

### `render_model_create(render_model_id: int) → RID`

[openxr_render_model_extension.cpp, строка 340](../source/modules/ce9722dc816cff.html#f15)

Создаёт объект модели рендеринга в OpenXR, используя идентификатор модели рендеринга.
**Примечание:** Эта функция доступна для зависимых расширений OpenXR, которые предоставляют идентификаторы моделей рендеринга для использования с расширением модели рендеринга.

<a id="entry-af69dfee0d24b2"></a>

### `render_model_destroy(render_model: RID) → void`

[openxr_render_model_extension.cpp, строка 436](../source/modules/ce9722dc816cff.html#f17)

Уничтожает объект модели рендеринга в OpenXR, ранее созданный с помощью `render_model_create`.
**Примечание:** Эта функция доступна для зависимых расширений OpenXR, которые предоставляют идентификаторы моделей рендеринга для использования с расширением модели рендеринга.

<a id="entry-50662ead1fba6d"></a>

### `render_model_get_all() → RID[]`

[openxr_render_model_extension.cpp, строка 460](../source/modules/ce9722dc816cff.html#f18)

Возвращает массив всех активных в данный момент моделей рендеринга, зарегистрированных с помощью этого расширения.

<a id="entry-028399fc6e1199"></a>

### `render_model_get_animatable_node_count(render_model: RID) → int`

[openxr_render_model_extension.cpp, строка 577](../source/modules/ce9722dc816cff.html#f25)

Модификаторы `const`

Возвращает количество анимируемых узлов в этой модели рендеринга.

<a id="entry-a80c1ffac3359b"></a>

### `render_model_get_animatable_node_name(render_model: RID, index: int) → String`

[openxr_render_model_extension.cpp, строка 584](../source/modules/ce9722dc816cff.html#f26)

Модификаторы `const`

Возвращает имя заданного анимируемого узла.

<a id="entry-f00da41acd5531"></a>

### `render_model_get_animatable_node_transform(render_model: RID, index: int) → Transform3D`

[openxr_render_model_extension.cpp, строка 610](../source/modules/ce9722dc816cff.html#f28)

Модификаторы `const`

Возвращает текущее локальное преобразование для анимируемого узла. Обновляется в каждом кадре.

<a id="entry-40c5c89ea82c85"></a>

### `render_model_get_confidence(render_model: RID) → int`

[openxr_render_model_extension.cpp, строка 556](../source/modules/ce9722dc816cff.html#f23)

Модификаторы `const`

Перечисление результата `XRPose.TrackingConfidence`

Возвращает достоверность отслеживания данных отслеживания для модели рендеринга.

<a id="entry-cce17e490cf641"></a>

### `render_model_get_root_transform(render_model: RID) → Transform3D`

[openxr_render_model_extension.cpp, строка 563](../source/modules/ce9722dc816cff.html#f24)

Модификаторы `const`

Возвращает корневое преобразование модели рендеринга. Это отслеживаемое положение относительно узла [XROrigin3D](type-XROrigin3D.md).

<a id="entry-28c64f408f022e"></a>

### `render_model_get_subaction_paths(render_model: RID) → PackedStringArray`

[openxr_render_model_extension.cpp, строка 484](../source/modules/ce9722dc816cff.html#f20)

Возвращает список активных путей поддействий для этого `render_model`.
**Примечание:** Если к вашим действиям привязаны устройства, отличные от доступных в предлагаемых привязках взаимодействия, эта информация показывает пути, связанные с привязками взаимодействия, имитируемыми этим устройством.

<a id="entry-af415f53fc6aec"></a>

### `render_model_get_top_level_path(render_model: RID) → String`

[openxr_render_model_extension.cpp, строка 531](../source/modules/ce9722dc816cff.html#f21)

Модификаторы `const`

Возвращает путь верхнего уровня, связанный с этим `render_model`. Если этот параметр указан, он определяет, связана ли модель рендеринга с руками игрока или другими частями тела.

<a id="entry-78b5fcd4c6bf68"></a>

### `render_model_is_animatable_node_visible(render_model: RID, index: int) → bool`

[openxr_render_model_extension.cpp, строка 596](../source/modules/ce9722dc816cff.html#f27)

Модификаторы `const`

Возвращает `true`, если этот анимируемый узел должен быть видимым.

<a id="entry-20b11402a38612"></a>

### `render_model_new_scene_instance(render_model: RID) → Node3D`

[openxr_render_model_extension.cpp, строка 472](../source/modules/ce9722dc816cff.html#f19)

Модификаторы `const`

Возвращает экземпляр подсцены, содержащей все узлы [MeshInstance3D](type-MeshInstance3D.md), позволяющие визуализировать модель рендеринга.

## Сигналы

<a id="entry-af1b09a1fe7f7d"></a>

### `render_model_added(render_model: RID)`

Вызывается при добавлении новой модели рендеринга.

<a id="entry-2c154ca8b5d0f0"></a>

### `render_model_removed(render_model: RID)`

Возникает при удалении модели рендеринга.

<a id="entry-1cbfaaed01cb72"></a>

### `render_model_top_level_path_changed(render_model: RID)`

Вызывается при изменении пути верхнего уровня, связанного с моделью рендеринга.

## Реализация в исходниках

- [modules/openxr/extensions/openxr_render_model_extension.cpp](../source/modules/ce9722dc816cff.html)
