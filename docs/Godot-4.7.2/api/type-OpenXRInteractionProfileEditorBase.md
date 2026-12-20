# OpenXRInteractionProfileEditorBase

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [HBoxContainer](type-HBoxContainer.md) → [BoxContainer](type-BoxContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/openxr/doc_classes/OpenXRInteractionProfileEditorBase.xml)

Базовый класс для редактирования профилей взаимодействия.

Это базовый класс для редакторов профилей взаимодействия, используемых редактором карты действий OpenXR. Его можно использовать для создания специальных редакторов для определенных профилей взаимодействия.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-0ae851996c29f4"></a>

### `setup(action_map: OpenXRActionMap, interaction_profile: OpenXRInteractionProfile) → void`

[openxr_interaction_profile_editor.cpp, строка 196](../source/modules/4abe81f623aef3.html#f12)

Настройте этот редактор для предоставленных `action_map` и `interaction_profile`.

## Реализация в исходниках

- [modules/openxr/editor/openxr_interaction_profile_editor.cpp](../source/modules/4abe81f623aef3.html)
- [modules/openxr/editor/openxr_interaction_profile_editor.h](../source/modules/128e9403066cba.html)
