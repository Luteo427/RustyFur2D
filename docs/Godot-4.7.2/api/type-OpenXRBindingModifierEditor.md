# OpenXRBindingModifierEditor

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PanelContainer](type-PanelContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRBindingModifierEditor.xml)

Редактор модификаторов привязки.

Это редактор модификаторов привязки по умолчанию, используемый в карте действий OpenXR.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-4b9096fc4607f4"></a>

### `get_binding_modifier() → OpenXRBindingModifier`

[openxr_binding_modifier_editor.h, строка 105](../source/modules/cf7429818cdb84.html#f0)

Модификаторы `const`

Возвращает [OpenXRBindingModifier](type-OpenXRBindingModifier.md), который в данный момент редактируется.

<a id="entry-d70d0a308152c3"></a>

### `setup(action_map: OpenXRActionMap, binding_modifier: OpenXRBindingModifier) → void`

[openxr_binding_modifier_editor.cpp, строка 282](../source/modules/bb8a458f987fed.html#f18)

Настройте этот редактор для предоставленных `action_map` и `binding_modifier`.

## Сигналы

<a id="entry-fa8af661ea665d"></a>

### `binding_modifier_removed(binding_modifier_editor: Object)`

Сигнал издается, когда пользователь нажимает кнопку удаления модификатора привязки для данного модификатора.

## Реализация в исходниках

- [modules/openxr/editor/openxr_binding_modifier_editor.cpp](../source/modules/bb8a458f987fed.html)
- [modules/openxr/editor/openxr_binding_modifier_editor.h](../source/modules/cf7429818cdb84.html)
