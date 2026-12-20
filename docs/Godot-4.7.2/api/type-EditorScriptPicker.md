# EditorScriptPicker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorResourcePicker](type-EditorResourcePicker.md) → [HBoxContainer](type-HBoxContainer.md) → [BoxContainer](type-BoxContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorScriptPicker.xml)

Элемент управления редактора Godot для выбора свойства `script` [Node](type-Node.md).

Подобно [EditorResourcePicker](type-EditorResourcePicker.md), этот узел [Control](type-Control.md) используется в доке Inspector редактора, но только для редактирования свойства `script` [Node](type-Node.md). Параметры по умолчанию для создания новых ресурсов всех возможных подтипов заменены специальными кнопками, которые открывают диалоговое окно «Прикрепить скрипт узла». Может использоваться с [EditorInspectorPlugin](type-EditorInspectorPlugin.md) для воссоздания того же поведения.
**Примечание:** Для работы пользовательских элементов контекстного меню необходимо задать `script_owner`.

editor · Создание экземпляра через ClassDB доступно

## Свойства

<a id="entry-65044d1c45146b"></a>

### `script_owner`

Тип `Node` · Запись `set_script_owner` · Чтение `get_script_owner`

Владелец [Node](type-Node.md) свойства скрипта, содержащего редактируемый ресурс.

## Дополнительные методы в дампе Windows

<a id="entry-6721d353c7faf7"></a>

### `set_script_owner(owner_node: Node) → void`

[editor_resource_picker.cpp, строка 1565](../source/editor/9de9baf6dfbf5f.html#f52)

Записывает значение свойства `script_owner`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8e44fd9b445ddf"></a>

### `get_script_owner() → Node`

[editor_resource_picker.cpp, строка 1569](../source/editor/9de9baf6dfbf5f.html#f53)

Возвращает значение свойства `script_owner`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/inspector/editor_resource_picker.cpp](../source/editor/9de9baf6dfbf5f.html)
