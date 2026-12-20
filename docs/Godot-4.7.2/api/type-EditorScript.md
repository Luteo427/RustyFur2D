# EditorScript

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorScript.xml)

Базовый скрипт, который можно использовать для добавления функций расширения в редактор.

Скрипты, расширяющие этот класс и реализующие его метод `_run`, можно запустить из меню **Файл > Выполнить** редактора скриптов (или нажатием `Ctrl + Shift + X`) во время работы редактора. Это полезно для добавления собственных функций редактора в Godot. Для более сложных дополнений рассмотрите возможность использования [EditorPlugin](type-EditorPlugin.md).
Если скрипт, расширяющий этот класс, также имеет глобальное имя класса, он будет включён в палитру команд редактора.
**Примечание:** Для расширения скриптов необходимо включить режим `tool`.
**Пример:** При запуске следующего скрипта будет выведено сообщение «Привет из редактора Godot!»:



```gdscript
@tool
extends EditorScript

func _run():
	print("Привет из редактора Godot!")
```




```csharp
using Godot;

[Tool]
public partial class HelloEditor : EditorScript
{
	public override void _Run()
	{
		GD.Print("Привет из редактора Godot!");
	}
}
```



**Примечание:** EditorScript это [RefCounted](type-RefCounted.md), то есть он уничтожается, если на него нет ссылок. Это может привести к ошибкам во время асинхронных операций, если на скрипт нет ссылок.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-db311e8920ea8a"></a>

### `_run() → void`

Модификаторы `virtual required`

Этот метод выполняется редактором при использовании **Файл > Выполнить**.

<a id="entry-46e11a9917fdf1"></a>

### `add_root_node(node: Node) → void`

[editor_script.cpp, строка 39](../source/editor/e5dd8df6bb709d.html#f0)

Делает `node` корнем текущей открытой сцены. Работает только если сцена пуста. Если `node` является экземпляром сцены, будет создана наследующая сцена.

**deprecated** Вместо этого используйте `EditorInterface.add_root_node`.

<a id="entry-3e7193562f32cd"></a>

### `get_editor_interface() → EditorInterface`

[editor_script.cpp, строка 54](../source/editor/e5dd8df6bb709d.html#f2)

Модификаторы `const`

Возвращает экземпляр синглтона [EditorInterface](type-EditorInterface.md).

**deprecated** [EditorInterface](type-EditorInterface.md) — это глобальный синглтон, доступ к которому можно получить напрямую по его имени.

<a id="entry-36aaec056a0250"></a>

### `get_scene() → Node`

[editor_script.cpp, строка 44](../source/editor/e5dd8df6bb709d.html#f1)

Модификаторы `const`

Возвращает корень [Node](type-Node.md) редактируемой (текущей) сцены. Эквивалент `EditorInterface.get_edited_scene_root`.

**deprecated** Вместо этого используйте `EditorInterface.get_edited_scene_root`.

## Реализация в исходниках

- [editor/script/editor_script.cpp](../source/editor/e5dd8df6bb709d.html)
