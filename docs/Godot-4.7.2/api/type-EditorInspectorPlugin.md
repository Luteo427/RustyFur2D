# EditorInspectorPlugin

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorInspectorPlugin.xml)

Плагин для добавления пользовательских редакторов свойств в инспектор.

[EditorInspectorPlugin](type-EditorInspectorPlugin.md) позволяет добавлять пользовательские редакторы свойств в [EditorInspector](type-EditorInspector.md).
При редактировании объекта вызывается функция `_can_handle`, которая должна возвращать `true`, если тип объекта поддерживается.
Если поддерживается, будет вызвана функция `_parse_begin`, позволяющая размещать пользовательские элементы управления в начале класса.
Затем для каждой категории и свойства вызываются `_parse_category` и `_parse_property`. Они также предоставляют возможность добавлять пользовательские элементы управления в инспектор.
Наконец, будет вызван `_parse_end`.
При каждом из этих вызовов можно вызывать функции «add».
Чтобы использовать [EditorInspectorPlugin](type-EditorInspectorPlugin.md), сначала зарегистрируйте его с помощью метода `EditorPlugin.add_inspector_plugin`.

editor · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Inspector plugins](../manual/tutorials/plugins/editor/inspector_plugins.html)

## Методы

<a id="entry-c88bc5c12b7fe7"></a>

### `_can_handle(object: Object) → bool`

Модификаторы `virtual const`

Возвращает `true`, если этот объект может быть обработан этим плагином.

<a id="entry-b2f80720b506f2"></a>

### `_parse_begin(object: Object) → void`

Модификаторы `virtual`

Вызывается, чтобы разрешить добавление элементов управления в начало списка свойств для `object`.

<a id="entry-19eab016731a47"></a>

### `_parse_category(object: Object, category: String) → void`

Модификаторы `virtual`

Вызывается, чтобы разрешить добавление элементов управления в начало категории в списке свойств для `object`.

<a id="entry-3f822ca889ed1b"></a>

### `_parse_end(object: Object) → void`

Модификаторы `virtual`

Вызывается, чтобы разрешить добавление элементов управления в конец списка свойств для `object`.

<a id="entry-54c8768af0c91e"></a>

### `_parse_group(object: Object, group: String) → void`

Модификаторы `virtual`

Вызывается, чтобы разрешить добавление элементов управления в начало группы или подгруппы в списке свойств для `object`.

<a id="entry-fa9e324ab252fa"></a>

### `_parse_property(object: Object, type: int, name: String, hint_type: int, hint_string: String, usage_flags: int, wide: bool) → bool`

Модификаторы `virtual`

Аргумент `type` · Перечисление `Variant.Type`

Аргумент `hint_type` · Перечисление `PropertyHint`

Аргумент `usage_flags` · Перечисление `PropertyUsageFlags` · Битовая маска `true`

Вызывается, чтобы разрешить добавление редакторов, специфичных для свойств, в список свойств для `object`. Добавленный элемент управления редактором должен расширять [EditorProperty](type-EditorProperty.md). Возврат `true` удаляет встроенный редактор для этого свойства, в противном случае позволяет вставить пользовательский редактор перед встроенным.

<a id="entry-a6c53edb4f33e3"></a>

### `add_custom_control(control: Control) → void`

[editor_inspector.cpp, строка 1756](../source/editor/08daa5bbb37598.html#f82)

Добавляет пользовательский элемент управления, который не обязательно является редактором свойств.

<a id="entry-f1ce2a3e130164"></a>

### `add_property_editor(property: String, editor: Control, add_to_end: bool = false, label: String = "") → void`

[editor_inspector.cpp, строка 1762](../source/editor/08daa5bbb37598.html#f83)

Добавляет редактор свойств для отдельного свойства. Элемент управления `editor` должен расширять [EditorProperty](type-EditorProperty.md).
Для свойства может быть несколько редакторов свойств. Если `add_to_end` равен `true`, этот недавно добавленный редактор будет отображаться после всех других редакторов свойства, у которых `add_to_end` равен `false`. Например, редактор использует этот параметр для добавления кнопки «Редактировать область» для `Sprite2D.region_rect` под обычным редактором [Rect2](type-Rect2.md).
`label` можно использовать для выбора пользовательской метки для редактора свойств в инспекторе. Если оставить пустым, метка вычисляется на основе имени свойства.

<a id="entry-a464b3b9e68726"></a>

### `add_property_editor_for_multiple_properties(label: String, properties: PackedStringArray, editor: Control) → void`

[editor_inspector.cpp, строка 1771](../source/editor/08daa5bbb37598.html#f84)

Добавляет редактор, позволяющий изменять несколько свойств. Элемент управления `editor` должен расширять [EditorProperty](type-EditorProperty.md).

## Реализация в исходниках

- [editor/inspector/editor_inspector.compat.inc](../source/editor/3d12189758b63f.html)
- [editor/inspector/editor_inspector.cpp](../source/editor/08daa5bbb37598.html)
