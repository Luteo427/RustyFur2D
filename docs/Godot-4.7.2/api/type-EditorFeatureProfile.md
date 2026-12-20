# EditorFeatureProfile

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorFeatureProfile.xml)

Профиль функций редактора, который можно использовать для отключения определенных функций.

Профиль функций редактора можно использовать для отключения определенных функций редактора Godot. При отключении функции не будут отображаться в редакторе, что делает редактор менее загроможденным. Это полезно в образовательных настройках для уменьшения путаницы или при работе в команде. Например, художники и дизайнеры уровней могут использовать профиль функций, который отключает редактор сценариев, чтобы избежать случайного внесения изменений в файлы, которые они не должны редактировать.
Для визуального управления профилями функций редактора используйте **Редактор > Управление профилями функций...** в верхней части окна редактора.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-df3085a6302a5f"></a>

### `get_feature_name(feature: int) → String`

[editor_feature_profile.cpp, строка 179](../source/editor/90e10386d15502.html#f11)

Аргумент `feature` · Перечисление `EditorFeatureProfile.Feature`

Возвращает понятное человеку имя указанного `feature`.

<a id="entry-358ab4d2760cbb"></a>

### `is_class_disabled(class_name: StringName) → bool`

[editor_feature_profile.cpp, строка 103](../source/editor/90e10386d15502.html#f1)

Модификаторы `const`

Возвращает `true`, если класс, указанный `class_name`, отключен. Если отключен, класс не будет отображаться в диалоговом окне Create New Node.

<a id="entry-44b83a9152ff9c"></a>

### `is_class_editor_disabled(class_name: StringName) → bool`

[editor_feature_profile.cpp, строка 118](../source/editor/90e10386d15502.html#f3)

Модификаторы `const`

Возвращает `true`, если редактирование для класса, указанного `class_name`, отключено. Если отключено, класс все равно будет отображаться в диалоговом окне Create New Node, но Inspector будет доступен только для чтения при выборе узла, который расширяет класс.

<a id="entry-d6b548e0538c4d"></a>

### `is_class_property_disabled(class_name: StringName, property: StringName) → bool`

[editor_feature_profile.cpp, строка 141](../source/editor/90e10386d15502.html#f5)

Модификаторы `const`

Возвращает `true`, если `property` отключено в классе, указанном `class_name`. Если свойство отключено, оно не будет отображаться в инспекторе при выборе узла, который расширяет класс, указанный `class_name`.

<a id="entry-bdbd9c2857bab2"></a>

### `is_feature_disabled(feature: int) → bool`

[editor_feature_profile.cpp, строка 174](../source/editor/90e10386d15502.html#f10)

Модификаторы `const`

Аргумент `feature` · Перечисление `EditorFeatureProfile.Feature`

Возвращает `true`, если `feature` отключена. Когда функция отключена, она полностью исчезнет из редактора.

<a id="entry-d1c1f49a146603"></a>

### `load_from_file(path: String) → int`

[editor_feature_profile.cpp, строка 234](../source/editor/90e10386d15502.html#f14)

Перечисление результата `Error`

Загружает профиль функций редактора из файла. Файл должен соответствовать формату JSON, полученному с помощью кнопки **Export** менеджера профилей функций или метода `save_to_file`.
**Примечание:** Профили функций, созданные через пользовательский интерфейс, загружаются из каталога `feature_profiles` в виде файла с расширением `.profile`. Папку конфигурации редактора можно найти с помощью `EditorPaths.get_config_dir`.

<a id="entry-eebf47e57f3dd1"></a>

### `save_to_file(path: String) → int`

[editor_feature_profile.cpp, строка 189](../source/editor/90e10386d15502.html#f13)

Перечисление результата `Error`

Сохраняет профиль функций редактора в файл в формате JSON. Затем его можно импортировать с помощью кнопки **Import** менеджера профилей функций или метода `load_from_file`.
**Примечание:** Профили функций, созданные через пользовательский интерфейс, сохраняются в каталоге `feature_profiles` в виде файла с расширением `.profile`. Папку конфигурации редактора можно найти с помощью `EditorPaths.get_config_dir`.

<a id="entry-07e012a52b3f55"></a>

### `set_disable_class(class_name: StringName, disable: bool) → void`

[editor_feature_profile.cpp, строка 95](../source/editor/90e10386d15502.html#f0)

Если `disable` равно `true`, отключает класс, указанный `class_name`. Если отключено, класс не будет отображаться в диалоговом окне «Создать новый узел».

<a id="entry-fa858858c3a394"></a>

### `set_disable_class_editor(class_name: StringName, disable: bool) → void`

[editor_feature_profile.cpp, строка 110](../source/editor/90e10386d15502.html#f2)

Если `disable` равно `true`, отключает редактирование для класса, указанного `class_name`. Если отключено, класс все равно будет отображаться в диалоговом окне «Создать новый узел», но инспектор будет доступен только для чтения при выборе узла, расширяющего класс.

<a id="entry-fc824bb0b1c918"></a>

### `set_disable_class_property(class_name: StringName, property: StringName, disable: bool) → void`

[editor_feature_profile.cpp, строка 125](../source/editor/90e10386d15502.html#f4)

Если `disable` равно `true`, отключает редактирование для `property` в классе, указанном `class_name`. Когда свойство отключено, оно не будет отображаться в инспекторе при выборе узла, который расширяет класс, указанный `class_name`.

<a id="entry-03827e93ad5ff2"></a>

### `set_disable_feature(feature: int, disable: bool) → void`

[editor_feature_profile.cpp, строка 169](../source/editor/90e10386d15502.html#f9)

Аргумент `feature` · Перечисление `EditorFeatureProfile.Feature`

Если `disable` равно `true`, отключает функцию редактора, указанную в `feature`. Когда функция отключена, она полностью исчезает из редактора.

## Константы и перечисления

<a id="entry-cf58ae9db8d059"></a>

### `FEATURE_3D`

Значение `0` · Перечисление `Feature`

3D-редактор. Если эта функция отключена, 3D-редактор не будет отображаться, но 3D-узлы будут по-прежнему отображаться в диалоговом окне «Создать новый узел».

<a id="entry-513ebf3479b554"></a>

### `FEATURE_SCRIPT`

Значение `1` · Перечисление `Feature`

Вкладка Script, которая содержит редактор скриптов и браузер ссылок на классы. Если эта функция отключена, вкладка Script не будет отображаться.

<a id="entry-528e2ac5149a76"></a>

### `FEATURE_ASSET_LIB`

Значение `2` · Перечисление `Feature`

Вкладка Asset Store. Если эта функция отключена, вкладка Asset Store отображаться не будет.

<a id="entry-20ea3ec5509128"></a>

### `FEATURE_SCENE_TREE`

Значение `3` · Перечисление `Feature`

Редактирование дерева сцены. Если эта функция отключена, док-станция дерева сцены будет по-прежнему видна, но будет доступна только для чтения.

<a id="entry-8b936f2388b62b"></a>

### `FEATURE_NODE_DOCK`

Значение `4` · Перечисление `Feature`

Док-станция Node. Если эта функция отключена, сигналы и группы не будут видны и не будут доступны для изменения из редактора.

**deprecated** Заменены на док-станции «Сигналы» и «Группы».

<a id="entry-67356af1a9eca1"></a>

### `FEATURE_FILESYSTEM_DOCK`

Значение `5` · Перечисление `Feature`

Док FileSystem. Если эта функция отключена, док FileSystem не будет виден.

<a id="entry-762f37466e0e66"></a>

### `FEATURE_IMPORT_DOCK`

Значение `6` · Перечисление `Feature`

Док импорта. Если эта функция отключена, док импорта не будет виден.

<a id="entry-90bd7df56f1a9e"></a>

### `FEATURE_HISTORY_DOCK`

Значение `7` · Перечисление `Feature`

Док истории. Если эта функция отключена, док истории не будет виден.

<a id="entry-d43788756641fa"></a>

### `FEATURE_GAME`

Значение `8` · Перечисление `Feature`

Вкладка «Игра», которая позволяет встраивать игровое окно и выбирать узлы, щелкая внутри него. Если эта функция отключена, вкладка «Игра» не будет отображаться.

<a id="entry-b92af323b9054e"></a>

### `FEATURE_SIGNALS_DOCK`

Значение `9` · Перечисление `Feature`

Панель «Сигналы». Если эта функция отключена, сигналы не будут видны и недоступны для изменения в редакторе.

<a id="entry-2504dc54377041"></a>

### `FEATURE_GROUPS_DOCK`

Значение `10` · Перечисление `Feature`

Панель «Группы». Если эта функция отключена, группы не будут видны и недоступны для изменения в редакторе.

<a id="entry-2717f923bf3fd6"></a>

### `FEATURE_MAX`

Значение `11` · Перечисление `Feature`

Представляет размер перечисления `Feature`.

## Реализация в исходниках

- [editor/settings/editor_feature_profile.cpp](../source/editor/90e10386d15502.html)
- [editor/settings/editor_feature_profile.h](../source/editor/fd49bed75b0f6a.html)
