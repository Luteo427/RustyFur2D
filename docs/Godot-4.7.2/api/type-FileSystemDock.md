# FileSystemDock

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [EditorDock](type-EditorDock.md) → [MarginContainer](type-MarginContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/FileSystemDock.xml)

Панель редактора Godot для управления файлами в проекте.

Этот класс доступен только в [EditorPlugin](type-EditorPlugin.md) и не может быть инстанцирован. Вы можете получить к нему доступ с помощью `EditorInterface.get_file_system_dock`.
Хотя [FileSystemDock](type-FileSystemDock.md) не предоставляет никаких методов для манипуляции файлами, он может прослушивать различные сигналы, связанные с файлами.

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-7a216528c4140d"></a>

### `add_resource_tooltip_plugin(plugin: EditorResourceTooltipPlugin) → void`

[filesystem_dock.cpp, строка 2980](../source/editor/b53bf042051266.html#f85)

Регистрирует новый [EditorResourceTooltipPlugin](type-EditorResourceTooltipPlugin.md).

<a id="entry-bfe825f656d27d"></a>

### `navigate_to_path(path: String) → void`

[filesystem_dock.cpp, строка 878](../source/editor/b53bf042051266.html#f22)

Устанавливает указанный `path` как текущий выбранный, гарантируя, что выбранный файл/каталог будет виден.

<a id="entry-32c3544e8f1ce9"></a>

### `remove_resource_tooltip_plugin(plugin: EditorResourceTooltipPlugin) → void`

[filesystem_dock.cpp, строка 2984](../source/editor/b53bf042051266.html#f86)

Удаляет [EditorResourceTooltipPlugin](type-EditorResourceTooltipPlugin.md). Не выполняется, если плагин не был добавлен ранее.

## Сигналы

<a id="entry-46c2f1b147e8f0"></a>

### `display_mode_changed()`

Выдается, когда пользователь переключает режим отображения файла или режим разделения.

<a id="entry-9a45f7da4b0017"></a>

### `file_removed(file: String)`

Выдается при удалении указанного `file`.

<a id="entry-a94bc6e1321bc4"></a>

### `files_moved(old_file: String, new_file: String)`

Выдается при перемещении файла из пути `old_file` в путь `new_file`.

<a id="entry-e022b6baad83ed"></a>

### `folder_color_changed()`

Издается при изменении цвета папок.

<a id="entry-1bf157cd4d4bf7"></a>

### `folder_moved(old_folder: String, new_folder: String)`

Выдается при перемещении папки из пути `old_folder` в путь `new_folder`.

<a id="entry-c5046ca567b7eb"></a>

### `folder_removed(folder: String)`

Выдается при удалении указанной `folder`.

<a id="entry-b80973144c8dba"></a>

### `inherit(file: String)`

Выдается при создании новой сцены, которая наследует сцену по пути `file`.

<a id="entry-8f097cc2651a12"></a>

### `instantiate(files: PackedStringArray)`

Генерируется, когда указанные сцены создаются в редакторе.

<a id="entry-393ffc9ea93028"></a>

### `resource_removed(resource: Resource)`

Генерируется при удалении файла внешнего `resource`.

<a id="entry-ef6888f1c72ec2"></a>

### `selection_changed()`

Вызывается при изменении выделения. Используйте `EditorInterface.get_selected_paths` в подключенном методе, чтобы получить выделенные пути.

## Реализация в исходниках

- [editor/docks/filesystem_dock.cpp](../source/editor/b53bf042051266.html)
- [editor/docks/filesystem_dock.h](../source/editor/a5e48291114fc9.html)
