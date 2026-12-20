# OpenXRRenderModel

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRRenderModel.xml)

Этот узел будет отображать модель рендеринга OpenXR.

Этот узел отобразит модель рендеринга OpenXR, получив доступ к соответствующему GLTF и обрабатывает все данные анимации (если подтверждается временем выполнения XR).
Модели рендеринга были введены, чтобы позволить показать правильную модель для контроллера (или другого устройства), который пользователь имеет в руках, поскольку карта действия OpenXR не предоставляет информацию об аппаратном обеспечении, используемом пользователем. Обратите внимание, что, хотя контроллер (или устройство) может быть несколько выведен в соответствии с профилем карты связанных действий, это опасный подход, поскольку пользователь может использовать аппаратное обеспечение, не известное во время разработки, а OpenXR будет просто моделировать доступный профиль взаимодействия.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-67106f4f9e5861"></a>

### `get_top_level_path() → String`

[openxr_render_model.cpp, строка 135](../source/modules/c286cf8c55937f.html#f4)

Модификаторы `const`

Возвращает путь верхнего уровня, связанный с этой моделью рендеринга.

## Свойства

<a id="entry-098909afa1a568"></a>

### `render_model`

Тип `RID` · Запись `set_render_model` · Чтение `get_render_model` · По умолчанию `RID()`

RID модели рендеринга для загрузки модели рендеринга, возвращаемый методом `OpenXRRenderModelExtension.render_model_create` или `OpenXRRenderModelExtension.render_model_get_all`.

## Сигналы

<a id="entry-d08b4cc3b19e05"></a>

### `render_model_top_level_path_changed()`

Выдается при изменении пути верхнего уровня данной модели рендеринга.

## Дополнительные методы в дампе Windows

<a id="entry-eba6caae40a61c"></a>

### `get_render_model() → RID`

[openxr_render_model.cpp, строка 161](../source/modules/c286cf8c55937f.html#f6)

Возвращает значение свойства `render_model`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-926d86f6865bf0"></a>

### `set_render_model(render_model: RID) → void`

[openxr_render_model.cpp, строка 165](../source/modules/c286cf8c55937f.html#f7)

Записывает значение свойства `render_model`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/openxr/scene/openxr_render_model.cpp](../source/modules/c286cf8c55937f.html)
