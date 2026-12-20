# EditorContextMenuPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorContextMenuPlugin.xml)

Плагин для добавления пользовательских контекстных меню в редакторе.

[EditorContextMenuPlugin](type-EditorContextMenuPlugin.md) позволяет добавлять пользовательские параметры в контекстное меню редактора.
В настоящее время контекстные меню поддерживаются для трех часто используемых областей: файловая система, дерево сцен и панель списка скриптов редактора.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-ccb3f36180863e"></a>

### `_popup_menu(paths: PackedStringArray) → void`

Модификаторы `virtual`

Вызывается при создании контекстного меню, пользовательские параметры можно добавлять с помощью функций `add_context_menu_item` или `add_context_menu_item_from_shortcut`. `paths` содержит текущие выбранные пути (в зависимости от меню), которые можно использовать для условного добавления параметров.

<a id="entry-0dbdfac65a5826"></a>

### `add_context_menu_item(name: String, callback: Callable, icon: Texture2D = null) → void`

[editor_context_menu_plugin.cpp, строка 47](../source/editor/8e689679950267.html#f2)

Добавить пользовательскую опцию в контекстное меню указанного слота плагина. Когда опция активирована, будет вызван `callback`. Обратный вызов должен принимать один аргумент [Array](type-Array.md); содержимое массива зависит от слота контекстного меню.


```
func _popup_menu(paths):
	add_context_menu_item("File Custom options", handle, ICON)
```


Если вы хотите назначить ярлык для пункта меню, используйте вместо этого `add_context_menu_item_from_shortcut`.

<a id="entry-8778d8700e4192"></a>

### `add_context_menu_item_from_shortcut(name: String, shortcut: Shortcut, icon: Texture2D = null) → void`

[editor_context_menu_plugin.cpp, строка 58](../source/editor/8e689679950267.html#f3)

Добавить пользовательскую опцию в контекстное меню указанного слота плагина. Опции будет назначен `shortcut` и повторно использовать ее обратный вызов. Сочетание клавиш должно быть предварительно зарегистрировано с помощью `add_menu_shortcut`.


```
func _init():
	add_menu_shortcut(SHORTCUT, handle)

func _popup_menu(paths):
	add_context_menu_item_from_shortcut("File Custom options", SHORTCUT, ICON)
```

<a id="entry-a764eba66e3445"></a>

### `add_context_submenu_item(name: String, menu: PopupMenu, icon: Texture2D = null) → void`

[editor_context_menu_plugin.cpp, строка 70](../source/editor/8e689679950267.html#f4)

Добавить подменю в контекстное меню указанного слота плагина. Подменю не обрабатывается автоматически, вам нужно подключиться к его сигналам самостоятельно. Также подменю освобождается при каждом всплывающем окне, поэтому каждый раз предоставляйте новый [PopupMenu](type-PopupMenu.md).


```
func _popup_menu(paths):
	var popup_menu = PopupMenu.new()
	popup_menu.add_item("Blue")
	popup_menu.add_item("White")
	popup_menu.id_pressed.connect(_on_color_submenu_option)

	add_context_submenu_item("Set Node Color", popup_menu)
```

<a id="entry-202cad54b33bd9"></a>

### `add_menu_shortcut(shortcut: Shortcut, callback: Callable) → void`

[editor_context_menu_plugin.cpp, строка 43](../source/editor/8e689679950267.html#f1)

Регистрирует ярлык, связанный с контекстным меню плагина. Этот метод должен быть вызван один раз (например, в `Object._init` плагина). `callback` будет вызван, когда пользователь нажмет указанный `shortcut`, пока контекст меню активен (например, док FileSystem находится в фокусе). Обратный вызов должен принимать один аргумент [Array](type-Array.md); содержимое массива зависит от слота контекстного меню.


```
func _init():
	add_menu_shortcut(SHORTCUT, handle)
```

## Константы и перечисления

<a id="entry-ad82a4dd3c13ed"></a>

### `CONTEXT_SLOT_SCENE_TREE`

Значение `0` · Перечисление `ContextMenuSlot`

Контекстное меню панели сцен. `_popup_menu` будет вызван со списком путей к текущим выбранным узлам, в то время как опция обратного вызова получит список текущих выбранных узлов.

<a id="entry-0e020cf7e88599"></a>

### `CONTEXT_SLOT_FILESYSTEM`

Значение `1` · Перечисление `ContextMenuSlot`

Контекстное меню дока FileSystem. `_popup_menu` и опция обратного вызова будут вызваны со списком путей к текущим выбранным файлам.

<a id="entry-1dd3823a0dc30f"></a>

### `CONTEXT_SLOT_SCRIPT_EDITOR`

Значение `2` · Перечисление `ContextMenuSlot`

Контекстное меню вкладок скриптов редактора скриптов. `_popup_menu` будет вызван с указанием пути к текущему редактируемому скрипту, в то время как опция обратного вызова получит ссылку на этот скрипт.

<a id="entry-17ea18c5add765"></a>

### `CONTEXT_SLOT_FILESYSTEM_CREATE`

Значение `3` · Перечисление `ContextMenuSlot`

Подменю "Создать..." контекстного меню дока файловой системы или раздел "Новый" главного контекстного меню при щелчке по пустому месту. `_popup_menu` и функция обратного вызова option будут вызваны с указанием пути к текущей выбранной папке. При щелчке по пустому месту список путей для метода popup будет пустым.


```
func _popup_menu(paths):
    if paths.is_empty():
        add_context_menu_item("New Image File...", create_image)
    else:
        add_context_menu_item("Image File...", create_image)
```

<a id="entry-7a2d4b03b67763"></a>

### `CONTEXT_SLOT_SCRIPT_EDITOR_CODE`

Значение `4` · Перечисление `ContextMenuSlot`

Контекстное меню редактора кода Script editor. `_popup_menu` будет вызван с путем к узлу [CodeEdit](type-CodeEdit.md). Вы можете получить его с помощью этого кода:


```
func _popup_menu(paths):
	var code_edit = Engine.get_main_loop().root.get_node(paths[0]);
```


Обратный вызов опции получит ссылку на этот узел. Вы можете использовать методы [CodeEdit](type-CodeEdit.md) для выполнения поиска символов и т. д.

<a id="entry-bdc3d248cfe6e3"></a>

### `CONTEXT_SLOT_SCENE_TABS`

Значение `5` · Перечисление `ContextMenuSlot`

Контекстное меню вкладок сцен. `_popup_menu` будет вызван с путем к выбранной сцене или пустым [PackedStringArray](type-PackedStringArray.md), если меню было открыто на пустом месте. Обратный вызов опции получит путь к выбранной сцене или пустую [String](type-String.md), если ни одна из сцен не была выбрана.

<a id="entry-871070e2c1b3f8"></a>

### `CONTEXT_SLOT_2D_EDITOR`

Значение `6` · Перечисление `ContextMenuSlot`

Контекстное меню основного меню правой кнопки мыши 2D-редактора. `_popup_menu` будет вызван с путями ко всем узлам [CanvasItem](type-CanvasItem.md) под курсором. Вы можете получить их с помощью этого кода:


```
func _popup_menu(paths):
	var canvas_item = Engine.get_main_loop().root.get_node(paths[0]); # Replace 0 with the desired index.
```


Массив paths пуст, если под курсором нет узлов. Обратный вызов опции получит типизированный массив узлов [CanvasItem](type-CanvasItem.md).

<a id="entry-7c3dcd2e6be61a"></a>

### `CONTEXT_SLOT_INSPECTOR_PROPERTY`

Значение `7` · Перечисление `ContextMenuSlot`

Контекстное меню инспектора, вызываемое правой кнопкой мыши. Метод `_popup_menu` будет вызван с массивом из двух элементов: первым будет идентификатор объекта, вторым — имя свойства. Объект можно получить по его идентификатору через `@GlobalScope.instance_from_id`, предварительно преобразовав ID в целое число. Функция обратного вызова опции получит напрямую экземпляр EditorProperty.

## Реализация в исходниках

- [editor/inspector/editor_context_menu_plugin.cpp](../source/editor/8e689679950267.html)
