# EditorInterface

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorInterface.xml)

Интерфейс редактора Godot.

[EditorInterface](type-EditorInterface.md) дает вам контроль над окном редактора Godot. Он позволяет настраивать окно, сохранять и (пере)загружать сцены, визуализировать предварительные просмотры сеток, проверять и редактировать ресурсы и объекты, а также предоставляет доступ к [EditorSettings](type-EditorSettings.md), [EditorFileSystem](type-EditorFileSystem.md), [EditorResourcePreview](type-EditorResourcePreview.md), [ScriptEditor](type-ScriptEditor.md), окну просмотра редактора и информации о сценах.
**Примечание:** Этот класс не должен быть инстанцирован напрямую. Вместо этого обращайтесь к синглтону напрямую по его имени.



```gdscript
var editor_settings = EditorInterface.get_editor_settings()
```




```csharp
// В C# доступ к нему можно получить через статическое свойство Singleton.
EditorSettings settings = EditorInterface.Singleton.GetEditorSettings();
```

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-46e11a9917fdf1"></a>

### `add_root_node(node: Node) → void`

[editor_interface.cpp, строка 374](../source/editor/0bc6025d5f51b6.html#f13)

Делает `node` корнем текущей открытой сцены. Работает только если сцена пуста. Если `node` является экземпляром сцены, будет создана наследующая сцена.

<a id="entry-758b424f605ccb"></a>

### `close_scene() → int`

[editor_interface.cpp, строка 788](../source/editor/0bc6025d5f51b6.html#f71)

Перечисление результата `Error`

Закрывает текущую активную сцену, отменяя любые ожидающие изменения в процессе. Возвращает `OK` в случае успеха или `ERR_DOES_NOT_EXIST`, если нет сцены для закрытия.

<a id="entry-856d803e9500d2"></a>

### `edit_node(node: Node) → void`

[editor_interface.cpp, строка 691](../source/editor/0bc6025d5f51b6.html#f57)

Редактирует заданный [Node](type-Node.md). Узел также будет выбран, если он находится внутри дерева сцены.

<a id="entry-c292ef7c072d8a"></a>

### `edit_resource(resource: Resource) → void`

[editor_interface.cpp, строка 687](../source/editor/0bc6025d5f51b6.html#f56)

Редактирует указанный [Resource](type-Resource.md). Если ресурс — это [Script](type-Script.md), вы также можете редактировать его с помощью `edit_script`, чтобы указать позицию строки и столбца.

<a id="entry-518b0b0ed256c1"></a>

### `edit_script(script: Script, line: int = -1, column: int = 0, grab_focus: bool = true) → void`

[editor_interface.cpp, строка 695](../source/editor/0bc6025d5f51b6.html#f58)

Редактирует заданный [Script](type-Script.md). Также можно указать строку и столбец, в которых следует открыть скрипт. Скрипт будет открыт с помощью редактора, настроенного пользователем для языка скрипта, который может быть внешним редактором.

<a id="entry-3c436435ce0332"></a>

### `get_base_control() → Control`

[editor_interface.cpp, строка 410](../source/editor/0bc6025d5f51b6.html#f17)

Модификаторы `const`

Возвращает основной контейнер окна редактора Godot. Например, вы можете использовать его для получения размера контейнера и размещения элементов управления соответствующим образом.
**Предупреждение:** Удаление и освобождение этого узла сделает редактор бесполезным и может привести к сбою.

<a id="entry-cb9bad8e763ec4"></a>

### `get_command_palette() → EditorCommandPalette`

[editor_interface.cpp, строка 82](../source/editor/0bc6025d5f51b6.html#f1)

Модификаторы `const`

Возвращает экземпляр редактора [EditorCommandPalette](type-EditorCommandPalette.md).
**Предупреждение:** Удаление и освобождение этого узла сделает часть редактора бесполезной и может привести к сбою.

<a id="entry-627b94a3428f7d"></a>

### `get_current_directory() → String`

[editor_interface.cpp, строка 673](../source/editor/0bc6025d5f51b6.html#f53)

Модификаторы `const`

Возвращает текущий каталог, просматриваемый в [FileSystemDock](type-FileSystemDock.md). Если выбран файл, его базовый каталог будет возвращен с использованием `String.get_base_dir`.

<a id="entry-b2097d7220c5d1"></a>

### `get_current_feature_profile() → String`

[editor_interface.cpp, строка 487](../source/editor/0bc6025d5f51b6.html#f36)

Модификаторы `const`

Возвращает имя текущего активированного профиля функций. Если в данный момент активен профиль по умолчанию, вместо него возвращается пустая строка.
Чтобы получить ссылку на [EditorFeatureProfile](type-EditorFeatureProfile.md), необходимо загрузить профиль функций с помощью `EditorFeatureProfile.load_from_file`.
**Примечание:** Профили функций, созданные через пользовательский интерфейс, загружаются из каталога `feature_profiles` в виде файла с расширением `.profile`. Папку конфигурации редактора можно найти с помощью `EditorPaths.get_config_dir`.

<a id="entry-389dbbd2b0082a"></a>

### `get_current_path() → String`

[editor_interface.cpp, строка 669](../source/editor/0bc6025d5f51b6.html#f52)

Модификаторы `const`

Возвращает текущий путь, просматриваемый в [FileSystemDock](type-FileSystemDock.md).

<a id="entry-e3801effec17b5"></a>

### `get_edited_scene_root() → Node`

[editor_interface.cpp, строка 724](../source/editor/0bc6025d5f51b6.html#f63)

Модификаторы `const`

Возвращает корень [Node](type-Node.md) отредактированной (текущей) сцены.

<a id="entry-bdeac26f324318"></a>

### `get_editor_language() → String`

[editor_interface.cpp, строка 451](../source/editor/0bc6025d5f51b6.html#f27)

Модификаторы `const`

Возвращает язык, используемый в данный момент для интерфейса редактора.

<a id="entry-1db18cd9a1ae08"></a>

### `get_editor_main_screen() → VBoxContainer`

[editor_interface.cpp, строка 414](../source/editor/0bc6025d5f51b6.html#f18)

Модификаторы `const`

Возвращает элемент управления редактора, отвечающий за плагины и инструменты главного экрана. Используйте его с плагинами, реализующими `EditorPlugin._has_main_screen`.
**Примечание:** Этот узел является [VBoxContainer](type-VBoxContainer.md), что означает, что если вы добавляете к нему дочерний элемент [Control](type-Control.md), вам необходимо установить `Control.size_flags_vertical` дочернего элемента на `Control.SIZE_EXPAND_FILL`, чтобы он использовал все доступное пространство.
**Предупреждение:** Удаление и освобождение этого узла сделает часть редактора бесполезной и может привести к сбою.

<a id="entry-e5e25687c557e1"></a>

### `get_editor_paths() → EditorPaths`

[editor_interface.cpp, строка 90](../source/editor/0bc6025d5f51b6.html#f3)

Модификаторы `const`

Возвращает синглтон [EditorPaths](type-EditorPaths.md).

<a id="entry-53b1fa4ac8b7f1"></a>

### `get_editor_scale() → float`

[editor_interface.cpp, строка 447](../source/editor/0bc6025d5f51b6.html#f26)

Модификаторы `const`

Возвращает фактический масштаб пользовательского интерфейса редактора (`1.0` соответствует 100% масштабу). Это можно использовать для настройки положения и размеров элементов интерфейса, добавленных плагинами.
**Примечание:** Это значение устанавливается через параметры `EditorSettings.interface/editor/appearance/display_scale` и `EditorSettings.interface/editor/appearance/custom_display_scale`. Для корректного применения изменений необходимо перезапустить редактор.

<a id="entry-abf260392d9853"></a>

### `get_editor_settings() → EditorSettings`

[editor_interface.cpp, строка 102](../source/editor/0bc6025d5f51b6.html#f6)

Модификаторы `const`

Возвращает экземпляр [EditorSettings](type-EditorSettings.md) редактора.

<a id="entry-fa11e26f703ab2"></a>

### `get_editor_theme() → Theme`

[editor_interface.cpp, строка 406](../source/editor/0bc6025d5f51b6.html#f16)

Модификаторы `const`

Возвращает [Theme](type-Theme.md) редактора.
**Примечание:** При создании пользовательского интерфейса редактора предпочитайте получать доступ к элементам темы напрямую из узлов вашего графического интерфейса с помощью методов `get_theme_*`.

<a id="entry-89bb703c75a142"></a>

### `get_editor_toaster() → EditorToaster`

[editor_interface.cpp, строка 106](../source/editor/0bc6025d5f51b6.html#f7)

Модификаторы `const`

Возвращает [EditorToaster](type-EditorToaster.md) редактора.

<a id="entry-16f839f10e63c5"></a>

### `get_editor_undo_redo() → EditorUndoRedoManager`

[editor_interface.cpp, строка 110](../source/editor/0bc6025d5f51b6.html#f8)

Модификаторы `const`

Возвращает [EditorUndoRedoManager](type-EditorUndoRedoManager.md) редактора.

<a id="entry-d03a2471ebf0ac"></a>

### `get_editor_viewport_2d() → SubViewport`

[editor_interface.cpp, строка 422](../source/editor/0bc6025d5f51b6.html#f20)

Модификаторы `const`

Возвращает 2D-редактор [SubViewport](type-SubViewport.md). У него нет камеры. Вместо этого преобразования вида выполняются напрямую и могут быть доступны с помощью `Viewport.global_canvas_transform`.

<a id="entry-8c1bd79de1d9fe"></a>

### `get_editor_viewport_3d(idx: int = 0) → SubViewport`

[editor_interface.cpp, строка 426](../source/editor/0bc6025d5f51b6.html#f21)

Модификаторы `const`

Возвращает указанный 3D-редактор [SubViewport](type-SubViewport.md), от `0` до `3`. Окно просмотра можно использовать для доступа к активным камерам редактора с помощью `Viewport.get_camera_3d`.

<a id="entry-9c06f213768ec0"></a>

### `get_file_system_dock() → FileSystemDock`

[editor_interface.cpp, строка 657](../source/editor/0bc6025d5f51b6.html#f49)

Модификаторы `const`

Возвращает экземпляр редактора [FileSystemDock](type-FileSystemDock.md).
**Предупреждение:** Удаление и освобождение этого узла сделает часть редактора бесполезной и может привести к сбою.

<a id="entry-4e7a3ec130f95f"></a>

### `get_inspector() → EditorInspector`

[editor_interface.cpp, строка 677](../source/editor/0bc6025d5f51b6.html#f54)

Модификаторы `const`

Возвращает экземпляр редактора [EditorInspector](type-EditorInspector.md).
**Предупреждение:** Удаление и освобождение этого узла сделает часть редактора бесполезной и может привести к сбою.

<a id="entry-994eb58c0af466"></a>

### `get_node_3d_rotate_snap() → float`

[editor_interface.cpp, строка 463](../source/editor/0bc6025d5f51b6.html#f30)

Модификаторы `const`

Возвращает значение, на которое установлена привязка к вращательному полю в 3D-редакторе.

<a id="entry-d0345d8033032f"></a>

### `get_node_3d_scale_snap() → float`

[editor_interface.cpp, строка 467](../source/editor/0bc6025d5f51b6.html#f31)

Модификаторы `const`

Возвращает количество единиц, на которое установлена привязка масштаба в 3D-редакторе.

<a id="entry-a34d7444445348"></a>

### `get_node_3d_translate_snap() → float`

[editor_interface.cpp, строка 459](../source/editor/0bc6025d5f51b6.html#f29)

Модификаторы `const`

Возвращает значение, на которое установлена привязка к перемещению в 3D-редакторе.

<a id="entry-8092e46f004fcb"></a>

### `get_open_scene_roots() → Node[]`

[editor_interface.cpp, строка 750](../source/editor/0bc6025d5f51b6.html#f66)

Модификаторы `const`

Возвращает массив со ссылками на корневые узлы открытых в данный момент сцен.

<a id="entry-7a00ee314e6fe8"></a>

### `get_open_scenes() → PackedStringArray`

[editor_interface.cpp, строка 728](../source/editor/0bc6025d5f51b6.html#f64)

Модификаторы `const`

Возвращает массив с путями к файлам открытых в данный момент сцен.

<a id="entry-266bfb0bcc95d7"></a>

### `get_playing_scene() → String`

[editor_interface.cpp, строка 814](../source/editor/0bc6025d5f51b6.html#f77)

Модификаторы `const`

Возвращает имя сцены, которая воспроизводится. Если в данный момент сцена не воспроизводится, возвращает пустую строку.

<a id="entry-6e67ac8a44045d"></a>

### `get_resource_filesystem() → EditorFileSystem`

[editor_interface.cpp, строка 86](../source/editor/0bc6025d5f51b6.html#f2)

Модификаторы `const`

Возвращает экземпляр [EditorFileSystem](type-EditorFileSystem.md) редактора.

<a id="entry-b94a495e10c6ca"></a>

### `get_resource_previewer() → EditorResourcePreview`

[editor_interface.cpp, строка 94](../source/editor/0bc6025d5f51b6.html#f4)

Модификаторы `const`

Возвращает экземпляр [EditorResourcePreview](type-EditorResourcePreview.md) редактора.

<a id="entry-f957d61a51572c"></a>

### `get_script_editor() → ScriptEditor`

[editor_interface.cpp, строка 418](../source/editor/0bc6025d5f51b6.html#f19)

Модификаторы `const`

Возвращает экземпляр редактора [ScriptEditor](type-ScriptEditor.md).
**Предупреждение:** Удаление и освобождение этого узла сделает часть редактора бесполезной и может привести к сбою.

<a id="entry-1258ec9a636f0e"></a>

### `get_selected_paths() → PackedStringArray`

[editor_interface.cpp, строка 665](../source/editor/0bc6025d5f51b6.html#f51)

Модификаторы `const`

Возвращает массив, содержащий пути к текущим выбранным файлам (и каталогам) в [FileSystemDock](type-FileSystemDock.md).

<a id="entry-b755e9b3e5f6f6"></a>

### `get_selection() → EditorSelection`

[editor_interface.cpp, строка 98](../source/editor/0bc6025d5f51b6.html#f5)

Модификаторы `const`

Возвращает экземпляр [EditorSelection](type-EditorSelection.md) редактора.

<a id="entry-097e6eb5a0bc79"></a>

### `get_unsaved_scenes() → PackedStringArray`

[editor_interface.cpp, строка 738](../source/editor/0bc6025d5f51b6.html#f65)

Модификаторы `const`

Возвращает массив путей к файлам несохраненных сцен.

<a id="entry-ac216e8d426637"></a>

### `inspect_object(object: Object, for_property: String = "", inspector_only: bool = false) → void`

[editor_interface.cpp, строка 683](../source/editor/0bc6025d5f51b6.html#f55)

Показывает заданное свойство для заданного `object` в доке Inspector редактора. Если `inspector_only` равно `true`, плагины не будут пытаться редактировать `object`.

<a id="entry-74daa842c04598"></a>

### `is_multi_window_enabled() → bool`

[editor_interface.cpp, строка 443](../source/editor/0bc6025d5f51b6.html#f25)

Модификаторы `const`

Возвращает `true`, если в редакторе включена поддержка нескольких окон. Поддержка нескольких окон включена, если *все* из следующих утверждений истинны:
- `EditorSettings.interface/multi_window/enable` равно `true`.
- `EditorSettings.interface/editor/display/single_window_mode` равно `false`.
- `Viewport.gui_embed_subwindows` равно `false`. Это значение принудительно устанавливается в `true` на платформах, не поддерживающих несколько окон, таких как веб-версия, или при использовании аргумента командной строки `--single-window` [Справка](../manual/tutorials/editor/command_line_tutorial.html).

<a id="entry-c5be436a56e795"></a>

### `is_node_3d_snap_enabled() → bool`

[editor_interface.cpp, строка 455](../source/editor/0bc6025d5f51b6.html#f28)

Модификаторы `const`

Возвращает `true`, если в 3D-редакторе в данный момент включен режим привязки, и `false` в противном случае.

<a id="entry-0703c9987afc27"></a>

### `is_object_edited(object: Object) → bool`

[editor_interface.cpp, строка 719](../source/editor/0bc6025d5f51b6.html#f62)

Модификаторы `const`

Возвращает `true`, если объект был помечен как отредактированный с помощью `set_object_edited`.

<a id="entry-2b512b3e087ba2"></a>

### `is_playing_scene() → bool`

[editor_interface.cpp, строка 810](../source/editor/0bc6025d5f51b6.html#f76)

Модификаторы `const`

Возвращает `true`, если сцена в данный момент воспроизводится, `false` в противном случае. Остановленные сцены считаются воспроизводимыми.

<a id="entry-66d54bcfa22de9"></a>

### `is_plugin_enabled(plugin: String) → bool`

[editor_interface.cpp, строка 400](../source/editor/0bc6025d5f51b6.html#f15)

Модификаторы `const`

Возвращает `true`, если указанный `plugin` включен. Имя плагина совпадает с именем его каталога.

<a id="entry-bed8a7125fe8bd"></a>

### `make_mesh_previews(meshes: Mesh[], preview_size: int) → Texture2D[]`

[editor_interface.cpp, строка 151](../source/editor/0bc6025d5f51b6.html#f11)

Возвращает предварительные просмотры сетки, отрисованные в заданном размере, как [Array](type-Array.md) из [Texture2D](type-Texture2D.md)-ов.

<a id="entry-b7dd79a1bcc123"></a>

### `mark_scene_as_unsaved() → void`

[editor_interface.cpp, строка 779](../source/editor/0bc6025d5f51b6.html#f69)

Отмечает текущую вкладку сцены как несохраненную.

<a id="entry-095628722b9a1a"></a>

### `open_scene_from_path(scene_filepath: String, set_inherited: bool = false) → void`

[editor_interface.cpp, строка 699](../source/editor/0bc6025d5f51b6.html#f59)

Открывает сцену по указанному пути. Если `set_inherited` равен `true`, создает новую унаследованную сцену.

<a id="entry-6e74d0fb75a820"></a>

### `play_current_scene() → void`

[editor_interface.cpp, строка 798](../source/editor/0bc6025d5f51b6.html#f73)

Воспроизводит текущую активную сцену.

<a id="entry-60b3512906bf66"></a>

### `play_custom_scene(scene_filepath: String) → void`

[editor_interface.cpp, строка 802](../source/editor/0bc6025d5f51b6.html#f74)

Воспроизводит сцену, указанную в пути к файлу.

<a id="entry-e9e0b4c6e726e7"></a>

### `play_main_scene() → void`

[editor_interface.cpp, строка 794](../source/editor/0bc6025d5f51b6.html#f72)

Играет главную сцену.

<a id="entry-95dca361c06cf9"></a>

### `popup_create_dialog(callback: Callable, base_type: StringName = "", current_type: String = "", dialog_title: String = "", type_blocklist: StringName[] = []) → void`

[editor_interface.cpp, строка 568](../source/editor/0bc6025d5f51b6.html#f42)

Открывает диалоговое окно редактора для создания объекта.
Параметр `callback` должен принимать один аргумент типа [String](type-String.md), который будет содержать имя типа выбранного объекта (или путь к скрипту типа, если тип создан из скрипта), или пустую строку, если ни один элемент не выбран.
Параметр `base_type` указывает базовый тип отображаемых объектов. Например, если вы установите его значение на "Resource", в диалоговом окне создания будут отображаться все типы, производные от [Resource](type-Resource.md).
Параметр `current_type` будет передан в поле поиска диалогового окна создания, и указанный тип можно будет сразу выбрать при появлении диалогового окна. Если `current_type` не является производным от `base_type`, в диалоговом окне не будет результатов этого типа.
Параметр `dialog_title` позволяет определить пользовательский заголовок для диалогового окна. Это полезно, если вы хотите точно указать на назначение диалогового окна. Если параметр `dialog_title` является пустой строкой, в качестве заголовка по умолчанию будет использоваться «Создать новый базовый тип».
Параметр `type_blocklist` содержит список имен типов, и типы из этого списка будут скрыты из диалога создания.
**Примечание:** Попытка указать базовый тип в параметре `type_blocklist` скроет из диалога создания все типы, производные от базового типа.

**experimental** 

<a id="entry-e671a45f351d47"></a>

### `popup_dialog(dialog: Window, rect: Rect2i = Rect2i(0, 0, 0, 0)) → void`

[editor_interface.cpp, строка 471](../source/editor/0bc6025d5f51b6.html#f32)

Выводит `dialog` в пользовательском интерфейсе редактора с помощью `Window.popup_exclusive`. Диалог не должен иметь текущего родителя, в противном случае метод не сработает.
См. также `Window.set_unparent_when_invisible`.

<a id="entry-7172beaebb5538"></a>

### `popup_dialog_centered(dialog: Window, minsize: Vector2i = Vector2i(0, 0)) → void`

[editor_interface.cpp, строка 475](../source/editor/0bc6025d5f51b6.html#f33)

Выводит `dialog` в пользовательском интерфейсе редактора с помощью `Window.popup_exclusive_centered`. Диалог не должен иметь текущего родителя, в противном случае метод не сработает.
См. также `Window.set_unparent_when_invisible`.

<a id="entry-b6f44c72d9a64b"></a>

### `popup_dialog_centered_clamped(dialog: Window, minsize: Vector2i = Vector2i(0, 0), fallback_ratio: float = 0.75) → void`

[editor_interface.cpp, строка 483](../source/editor/0bc6025d5f51b6.html#f35)

Выводит `dialog` в пользовательском интерфейсе редактора с помощью `Window.popup_exclusive_centered_clamped`. Диалог не должен иметь текущего родителя, в противном случае метод не сработает.
См. также `Window.set_unparent_when_invisible`.

<a id="entry-d853e4fd5de0a9"></a>

### `popup_dialog_centered_ratio(dialog: Window, ratio: float = 0.8) → void`

[editor_interface.cpp, строка 479](../source/editor/0bc6025d5f51b6.html#f34)

Выводит `dialog` в пользовательском интерфейсе редактора с помощью `Window.popup_exclusive_centered_ratio`. Диалог не должен иметь текущего родителя, в противном случае метод не сработает.
См. также `Window.set_unparent_when_invisible`.

<a id="entry-562a17bb6eaa6e"></a>

### `popup_method_selector(object: Object, callback: Callable, current_value: String = "") → void`

[editor_interface.cpp, строка 537](../source/editor/0bc6025d5f51b6.html#f40)

Открывает диалог редактора для выбора метода из `object`. `callback` должен принимать один аргумент типа [String](type-String.md), который будет содержать имя выбранного метода или будет пустым, если диалог будет отменен. Если указано `current_value`, метод будет автоматически выбран в списке методов, если он существует.

<a id="entry-92eb1f8b596f32"></a>

### `popup_node_selector(callback: Callable, valid_types: StringName[] = [], current_value: Node = null) → void`

[editor_interface.cpp, строка 497](../source/editor/0bc6025d5f51b6.html#f38)

Открывает диалог редактора для выбора [Node](type-Node.md) из редактируемой сцены. `callback` должен принимать один аргумент типа [NodePath](type-NodePath.md). Он вызывается для выбранного [NodePath](type-NodePath.md) или пустого пути `^""`, если диалог отменен. Если указан `valid_types`, диалог покажет только узлы, соответствующие одному из перечисленных типов узлов. Если указан `current_value`, узел будет автоматически выбран в дереве, если он существует.
**Пример:** Отобразить диалог выбора узла, как только этот узел будет добавлен в дерево в первый раз:


```
func _ready():
	if Engine.is_editor_hint():
		EditorInterface.popup_node_selector(_on_node_selected, ["Button"])

func _on_node_selected(node_path):
	if node_path.is_empty():
		print("node selection canceled")
	else:
		print("selected ", node_path)
```

<a id="entry-d0ac4a387fe093"></a>

### `popup_property_selector(object: Object, callback: Callable, type_filter: PackedInt32Array = PackedInt32Array(), current_value: String = "") → void`

[editor_interface.cpp, строка 517](../source/editor/0bc6025d5f51b6.html#f39)

Открывает диалог редактора для выбора свойств из `object`. `callback` должен принимать один аргумент типа [NodePath](type-NodePath.md). Он вызывается для выбранного пути свойства (см. `NodePath.get_as_property_path`) или пустого пути `^""`, если диалог отменен. Если указан `type_filter`, диалог покажет только свойства, которые соответствуют одному из перечисленных значений `Variant.Type`. Если указан `current_value`, свойство будет автоматически выбрано в списке свойств, если оно существует.


```
func _ready():
	if Engine.is_editor_hint():
		EditorInterface.popup_property_selector(this, _on_property_selected, [TYPE_INT])

func _on_property_selected(property_path):
	if property_path.is_empty():
		print("property selection canceled")
	else:
		print("selected ", property_path)
```

<a id="entry-111bdd5018c0bc"></a>

### `popup_quick_open(callback: Callable, base_types: StringName[] = []) → void`

[editor_interface.cpp, строка 550](../source/editor/0bc6025d5f51b6.html#f41)

Открывает диалог редактора для быстрого выбора файла ресурсов. `callback` должен принимать один аргумент типа [String](type-String.md), который будет содержать путь к выбранному ресурсу или будет пустым, если диалог будет отменен. Если указан `base_types`, диалог покажет только ресурсы, соответствующие этим типам. Поддерживаются только типы, производные от [Resource](type-Resource.md).

<a id="entry-24d34b8c6c0640"></a>

### `reload_scene_from_path(scene_filepath: String) → void`

[editor_interface.cpp, строка 706](../source/editor/0bc6025d5f51b6.html#f60)

Перезагружает сцену по указанному пути. Если сцена не открыта, операция завершится неудачей.

<a id="entry-e31eee57cf24a5"></a>

### `restart_editor(save: bool = true) → void`

[editor_interface.cpp, строка 73](../source/editor/0bc6025d5f51b6.html#f0)

Перезапускает редактор. Это закрывает редактор и затем открывает тот же проект. Если `save` равен `true`, проект будет сохранен перед перезапуском.

<a id="entry-32cd0002099c65"></a>

### `save_all_scenes() → void`

[editor_interface.cpp, строка 784](../source/editor/0bc6025d5f51b6.html#f70)

Сохраняет все открытые сцены в редакторе.

<a id="entry-0950e79d340af7"></a>

### `save_scene() → int`

[editor_interface.cpp, строка 763](../source/editor/0bc6025d5f51b6.html#f67)

Перечисление результата `Error`

Сохраняет текущую активную сцену. Возвращает либо `OK`, либо `ERR_CANT_CREATE`.

<a id="entry-1142a8819f43a9"></a>

### `save_scene_as(path: String, with_preview: bool = true) → void`

[editor_interface.cpp, строка 775](../source/editor/0bc6025d5f51b6.html#f68)

Сохраняет текущую активную сцену в виде файла по адресу `path`.

<a id="entry-4511b804d4351f"></a>

### `select_file(file: String) → void`

[editor_interface.cpp, строка 661](../source/editor/0bc6025d5f51b6.html#f50)

Выбирает файл с путем, указанным в `file`, в доке FileSystem.

<a id="entry-1f68cf6baafe9d"></a>

### `set_current_feature_profile(profile_name: String) → void`

[editor_interface.cpp, строка 491](../source/editor/0bc6025d5f51b6.html#f37)

Выбирает и активирует указанный профиль функций с заданным `profile_name`. Установите `profile_name` на пустую строку, чтобы сбросить до профиля функций по умолчанию.
Профиль функций можно создать программно с помощью класса [EditorFeatureProfile](type-EditorFeatureProfile.md).
**Примечание:** Активируемый профиль функций должен находиться в каталоге `feature_profiles` в виде файла с расширением `.profile`. Если профиль не найден, возникает ошибка. Папку конфигурации редактора можно найти с помощью `EditorPaths.get_config_dir`.

<a id="entry-1ef53fd4b237e6"></a>

### `set_main_screen_editor(name: String) → void`

[editor_interface.cpp, строка 431](../source/editor/0bc6025d5f51b6.html#f22)

Устанавливает текущий главный экран редактора на тот, который указан в `name`. `name` должен точно соответствовать названию соответствующей вкладки (например, `2D`, `3D`, `Script`, `Game` или `Asset Store` для вкладок по умолчанию).

<a id="entry-3eea3b5ff8bb3b"></a>

### `set_object_edited(object: Object, edited: bool) → void`

[editor_interface.cpp, строка 714](../source/editor/0bc6025d5f51b6.html#f61)

Если `edited` равно `true`, объект помечается как отредактированный.
**Примечание:** Этот метод в основном используется редактором для объектов на основе [Resource](type-Resource.md) для отслеживания их измененного состояния. Например, любые изменения открытой сцены, ресурса в инспекторе или отредактированного скрипта приведут к вызову этого метода с `true`. Сохранение сцены, скрипта или ресурса сбрасывает состояние редактирования, вызывая этот метод с `false`.
**Примечание:** Каждый вызов этого метода увеличивает номер отредактированной версии объекта. Это используется для отслеживания изменений в редакторе и для запуска процесса перегенерации эскизов для ресурсов.

<a id="entry-8fd7d94e608b1b"></a>

### `set_plugin_enabled(plugin: String, enabled: bool) → void`

[editor_interface.cpp, строка 396](../source/editor/0bc6025d5f51b6.html#f14)

Устанавливает включенный статус плагина. Имя плагина совпадает с именем его каталога.

<a id="entry-fb779fa40ffbff"></a>

### `stop_playing_scene() → void`

[editor_interface.cpp, строка 806](../source/editor/0bc6025d5f51b6.html#f75)

Останавливает текущую воспроизводимую сцену.

## Свойства

<a id="entry-a818756fbd7b4a"></a>

### `distraction_free_mode`

Тип `bool` · Запись `set_distraction_free_mode` · Чтение `is_distraction_free_mode_enabled`

Если `true`, включается режим без отвлекающих факторов, который скрывает боковые доки, чтобы увеличить пространство, доступное для основного вида.

<a id="entry-a8829c6ea11736"></a>

### `movie_maker_enabled`

Тип `bool` · Запись `set_movie_maker_enabled` · Чтение `is_movie_maker_enabled`

Если `true`, режим Movie Maker включен в редакторе. См. [MovieWriter](type-MovieWriter.md) для получения дополнительной информации.

## Дополнительные методы в дампе Windows

<a id="entry-25155d0b27e966"></a>

### `set_distraction_free_mode(enter: bool) → void`

[editor_interface.cpp, строка 435](../source/editor/0bc6025d5f51b6.html#f23)

Записывает значение свойства `distraction_free_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bf8b7c64fd10bd"></a>

### `is_distraction_free_mode_enabled() → bool`

[editor_interface.cpp, строка 439](../source/editor/0bc6025d5f51b6.html#f24)

Возвращает значение свойства `distraction_free_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-094b0aacb04ca7"></a>

### `set_movie_maker_enabled(enabled: bool) → void`

[editor_interface.cpp, строка 818](../source/editor/0bc6025d5f51b6.html#f78)

Записывает значение свойства `movie_maker_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20aa460776f555"></a>

### `is_movie_maker_enabled() → bool`

[editor_interface.cpp, строка 822](../source/editor/0bc6025d5f51b6.html#f79)

Возвращает значение свойства `movie_maker_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/editor_interface.compat.inc](../source/editor/be0b6421503c4d.html)
- [editor/editor_interface.cpp](../source/editor/0bc6025d5f51b6.html)
- [editor/editor_interface.h](../source/editor/50847a4afb5f6c.html)
