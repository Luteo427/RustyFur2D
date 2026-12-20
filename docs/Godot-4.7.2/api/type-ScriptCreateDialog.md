# ScriptCreateDialog

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ConfirmationDialog](type-ConfirmationDialog.md) → [AcceptDialog](type-AcceptDialog.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ScriptCreateDialog.xml)

Всплывающее диалоговое окно редактора Godot для создания новых файлов [Script](type-Script.md).

[ScriptCreateDialog](type-ScriptCreateDialog.md) создает файлы скриптов в соответствии с заданным шаблоном для заданного языка скриптов. Стандартное использование — настройка его полей перед вызовом одного из методов `Window.popup`.



```gdscript
func _ready():
	var dialog = ScriptCreateDialog.new();
	dialog.config("Node", "res://new_node.gd") # Для внутри-движкового типа.
	dialog.config("\"res://base_node.gd\"", "res://derived_node.gd") # Для типов сценариев.
	dialog.popup_centered()
```




```csharp
public override void _Ready()
{
	var dialog = new ScriptCreateDialog();
	dialog.Config("Node", "res://NewNode.cs"); // Для внутри-движкового типа.
	dialog.Config("\"res://BaseNode.cs\"", "res://DerivedNode.cs"); // Для типов сценариев.
	dialog.PopupCentered();
}
```

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0ca14fae631ac7"></a>

### `config(inherits: String, path: String, built_in_enabled: bool = true, load_enabled: bool = true) → void`

[script_create_dialog.cpp, строка 198](../source/editor/4deb58d6969ae9.html#f6)

Предварительно заполняет обязательные поля для настройки ScriptCreateDialog для использования.

## Свойства

<a id="entry-b9b44fcf98098d"></a>

### `dialog_hide_on_ok`

Тип `bool` · Запись `set_hide_on_ok` · Чтение `get_hide_on_ok` · Переопределяет `AcceptDialog` · По умолчанию `false`

Свойство унаследовано от [AcceptDialog](type-AcceptDialog.md). Здесь приведено значение для ScriptCreateDialog.

Если `true`, диалоговое окно будет скрыто при нажатии кнопки OK. Вы можете установить значение в `false` если хотите, например, сделать проверку ввода при получении сигнала `confirmed`, и обработать сокрытие диалога в своей собственной логике.
**Примечание:** Некоторые узлы, производные от этого класса, могут иметь другое значение по умолчанию, и потенциально их собственная встроенная логика переопределяет этот параметр. Например, [FileDialog](type-FileDialog.md) имеет значение по умолчанию `false` и собственный код проверки ввода, который вызывается при нажатии кнопки OK, который в конечном итоге скрывает диалог, если ввод является допустимым. Как таковое, это свойство не может быть использовано в [FileDialog](type-FileDialog.md) для отключения скрытия диалога при нажатии OK.

<a id="entry-17cb544d86992b"></a>

### `ok_button_text`

Тип `String` · Запись `set_ok_button_text` · Чтение `get_ok_button_text` · Переопределяет `AcceptDialog` · По умолчанию `"Create"`

Свойство унаследовано от [AcceptDialog](type-AcceptDialog.md). Здесь приведено значение для ScriptCreateDialog.

Текст, отображаемый кнопкой OK (см. `get_ok_button`). Если пусто, будет использован текст по умолчанию.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · Переопределяет `Window` · По умолчанию `"Attach Node Script"`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для ScriptCreateDialog.

Заголовок окна. Если [Window](type-Window.md) является собственным, стили заголовка, заданные в [Theme](type-Theme.md), не будут иметь никакого эффекта.

## Сигналы

<a id="entry-de8a95eb85da5f"></a>

### `script_created(script: Script)`

Вызывается, когда пользователь нажимает кнопку «ОК».

## Реализация в исходниках

- [editor/script/script_create_dialog.cpp](../source/editor/4deb58d6969ae9.html)
