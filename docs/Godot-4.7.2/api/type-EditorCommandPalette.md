# EditorCommandPalette

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ConfirmationDialog](type-ConfirmationDialog.md) → [AcceptDialog](type-AcceptDialog.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorCommandPalette.xml)

Палитра команд редактора Godot.

Объект, содержащий все доступные команды и текст их сочетаний клавиш. Доступ к этим командам можно получить через меню **Редактор > Палитра команд**.
Имена клавиш команд используют разделители косой черты для различения разделов, например: `"example/command1"`, тогда `example` будет именем раздела.



```gdscript
var command_palette = EditorInterface.get_command_palette()
# external_command — это функция, которая будет вызвана при выполнении команды.
var command_callable = Callable(self, "external_command").bind(arguments)
command_palette.add_command("command", "test/command",command_callable)
```




```csharp
EditorCommandPalette commandPalette = EditorInterface.Singleton.GetCommandPalette();
// external_command — это функция, которая будет вызвана при выполнении команды.
Callable commandCallable = new Callable(this, MethodName.ExternalCommand);
commandPalette.AddCommand("command", "test/command", commandCallable)
```



**Примечание:** Экземпляр этого класса не следует создавать напрямую. Вместо этого, получите доступ к синглтону (singleton), используя `EditorInterface.get_command_palette`.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-ac620de2002309"></a>

### `add_command(command_name: String, key_name: String, binded_callable: Callable, shortcut_text: String = "None") → void`

[editor_command_palette.cpp, строка 220](../source/editor/e6923b5d497dab.html#f8)

Добавляет пользовательскую команду в EditorCommandPalette.
- `command_name`: [String](type-String.md) (Имя **Command**. Отображается пользователю.)
- `key_name`: [String](type-String.md) (Имя клавиши для конкретной **Command**. Используется для уникальной идентификации **Command**.)
- `binded_callable`: [Callable](type-Callable.md) (Вызываемая **Command**. Будет выполнена при выборе **Command**.)
- `shortcut_text`: [String](type-String.md) (Текст сочетания клавиш **Command**, если доступен.)

<a id="entry-d2188c8caf1799"></a>

### `remove_command(key_name: String) → void`

[editor_command_palette.cpp, строка 214](../source/editor/e6923b5d497dab.html#f7)

Удаляет пользовательскую команду из EditorCommandPalette.
- `key_name`: [String](type-String.md) (Имя клавиши для конкретной **Command**.)

## Реализация в исходниках

- [editor/settings/editor_command_palette.cpp](../source/editor/e6923b5d497dab.html)
