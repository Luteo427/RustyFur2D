# EditorScenePostImport

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorScenePostImport.xml)

Постобработка сцен после импорта.

Импортированные сцены можно автоматически изменять сразу после импорта, установив их свойство **Custom Script** Import на скрипт `tool`, который наследуется от этого класса.
Обратный вызов `_post_import` получает корневой узел импортированной сцены и возвращает измененную версию сцены:



```gdscript
@tool # Необходимо, чтобы он работал в редакторе.
extends EditorScenePostImport

# В этом примере изменяются все имена узлов.
# Вызывается сразу после импорта сцены и получает корневой узел.
func _post_import(scene):
	# Измените все имена узлов на "modified_[oldnodename]"
	iterate(scene)
	return scene # Не забудьте вернуть импортированную сцену.

func iterate(node):
	if node != null:
		node.name = "modified_" + node.name
		for child in node.get_children():
			iterate(child)
```




```csharp
using Godot;

// В этом примере изменяются все имена узлов.
// Вызывается сразу после импорта сцены и получает корневой узел.
[Tool]
public partial class NodeRenamer : EditorScenePostImport
{
	public override GodotObject _PostImport(Node scene)
	{
		// Измените все имена узлов на "modified_[oldnodename]"
		Iterate(scene);
		return scene; // Не забудьте вернуть импортированную сцену.
	}

	public void Iterate(Node node)
	{
		if (node != null)
		{
			node.Name = $"modified_{node.Name}";
			foreach (Node child in node.GetChildren())
			{
				Iterate(child);
			}
		}
	}
}
```

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Importing 3D scenes: Configuration: Using import scripts for automation](../manual/tutorials/assets_pipeline/importing_3d_scenes/import_configuration.html#using-import-scripts-for-automation)

## Методы

<a id="entry-f5217fa4ef4370"></a>

### `_post_import(scene: Node) → Object`

Модификаторы `virtual`

Вызывается после импорта сцены. Этот метод должен возвращать измененную версию сцены.

<a id="entry-ae24b12fad0a64"></a>

### `get_source_file() → String`

[resource_importer_scene.cpp, строка 138](../source/editor/8fa1a77ba17c87.html#f9)

Модификаторы `const`

Возвращает путь к исходному файлу, который был импортирован (например, `res://scene.dae`).

## Реализация в исходниках

- [editor/import/3d/resource_importer_scene.cpp](../source/editor/8fa1a77ba17c87.html)
