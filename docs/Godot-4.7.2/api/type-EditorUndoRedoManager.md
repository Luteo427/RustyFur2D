# EditorUndoRedoManager

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorUndoRedoManager.xml)

Управляет историей отмен открытых сцен, в редакторе.

[EditorUndoRedoManager](type-EditorUndoRedoManager.md) — это менеджер для объектов [UndoRedo](type-UndoRedo.md), связанных с отредактированными сценами. Каждая сцена имеет собственную историю отмен, а [EditorUndoRedoManager](type-EditorUndoRedoManager.md) гарантирует, что каждое действие, выполненное в редакторе, будет связано с соответствующей сценой. Для действий, не связанных со сценами (редактирование [ProjectSettings](type-ProjectSettings.md), внешние ресурсы и т. д.), используется отдельная глобальная история.
Использование в основном такое же, как и [UndoRedo](type-UndoRedo.md). Вы создаете и фиксируете действия, а менеджер автоматически решает изнутри, к каким сценам они относятся. Сцена выводится на основе первой операции в действии с использованием объекта из операции. Правила следующие:
- Если объект — [Node](type-Node.md), используйте текущую отредактированную сцену;
- Если объект — встроенный ресурс, используйте сцену из его пути;
- Если объект — внешний ресурс или что-то еще, используйте глобальную историю.
Иногда это предположение может давать ложные результаты, поэтому вы можете предоставить пользовательский объект контекста при создании действия.
[EditorUndoRedoManager](type-EditorUndoRedoManager.md) предназначен для использования плагинами редактора Godot. Вы можете получить его с помощью `EditorPlugin.get_undo_redo`. Для нередакторного использования или плагинов, которым не нужно интегрироваться с историей отмен редактора, используйте вместо этого [UndoRedo](type-UndoRedo.md).
API менеджера в основном такой же, как в [UndoRedo](type-UndoRedo.md), поэтому вы можете обратиться к его документации за дополнительными примерами. Главное отличие в том, что [EditorUndoRedoManager](type-EditorUndoRedoManager.md) использует объект + имя метода для действий вместо [Callable](type-Callable.md).

editor · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-d438dd33405903"></a>

### `add_do_method(object: Object, method: StringName) → void`

[editor_undo_redo_manager.h, строка 98](../source/editor/f1588b135c18bf.html#f0)

Модификаторы `vararg`

Зарегистрируйте метод, который будет вызван при фиксации действия (т. е. действие «do»).
Если это первая операция, `object` будет использоваться для вывода истории отмены цели.

<a id="entry-dfc84b7b2f2c1f"></a>

### `add_do_property(object: Object, property: StringName, value: Variant) → void`

[editor_undo_redo_manager.cpp, строка 226](../source/editor/d1cca30b470316.html#f11)

Зарегистрируйте изменение значения свойства для "do".
Если это первая операция, `object` будет использоваться для вывода истории отмены цели.

<a id="entry-e15d8afcc1b3b7"></a>

### `add_do_reference(object: Object) → void`

[editor_undo_redo_manager.cpp, строка 236](../source/editor/d1cca30b470316.html#f13)

Зарегистрируйте ссылку для "do", которая будет стерта, если история "do" будет утеряна. Это полезно в основном для новых узлов, созданных для вызова "do". Не используйте для ресурсов.

<a id="entry-c2b56adb1d2b98"></a>

### `add_undo_method(object: Object, method: StringName) → void`

[editor_undo_redo_manager.h, строка 109](../source/editor/f1588b135c18bf.html#f1)

Модификаторы `vararg`

Зарегистрируйте метод, который будет вызван при отмене действия (т. е. действие «отменить»).
Если это первая операция, `object` будет использоваться для вывода целевой истории отмен.

<a id="entry-621ba02ac8ce7c"></a>

### `add_undo_property(object: Object, property: StringName, value: Variant) → void`

[editor_undo_redo_manager.cpp, строка 231](../source/editor/d1cca30b470316.html#f12)

Зарегистрируйте изменение значения свойства для «отмены».
Если это первая операция, `object` будет использоваться для вывода целевой истории отмен.

<a id="entry-2ca212861da415"></a>

### `add_undo_reference(object: Object) → void`

[editor_undo_redo_manager.cpp, строка 241](../source/editor/d1cca30b470316.html#f14)

Зарегистрируйте ссылку для "отмены", которая будет стерта, если история "отмены" будет утеряна. Это полезно в основном для узлов, удаленных с помощью вызова "do" (а не вызова "undo"!).

<a id="entry-0827da81a7bd12"></a>

### `clear_history(id: int = -99, increase_version: bool = true) → void`

[editor_undo_redo_manager.cpp, строка 447](../source/editor/d1cca30b470316.html#f27)

Очищает указанную историю отмены. Вы можете очистить историю для конкретной сцены, глобальную историю или для всех историй одновременно (кроме `REMOTE_HISTORY`), если `id` равно `INVALID_HISTORY`.
Если `increase_version` равно `true`, версия истории отмены будет увеличена, помечая её как несохранённую. Полезно для операций, изменяющих сцену, но не поддерживающих отмену.


```
var scene_root = EditorInterface.get_edited_scene_root()
var undo_redo = EditorInterface.get_editor_undo_redo()
undo_redo.clear_history(undo_redo.get_object_history_id(scene_root))
```


**Примечание:** Если вы хотите пометить отредактированную сцену как несохраненную, не очищая ее историю, используйте вместо этого `EditorInterface.mark_scene_as_unsaved`.

<a id="entry-f989af2d373b13"></a>

### `commit_action(execute: bool = true) → void`

[editor_undo_redo_manager.cpp, строка 246](../source/editor/d1cca30b470316.html#f15)

Фиксирует действие. Если `execute` равен `true` (по умолчанию), все методы/свойства "do" вызываются/устанавливаются при вызове этой функции.

<a id="entry-84b2d16cb89d2c"></a>

### `create_action(name: String, merge_mode: int = 0, custom_context: Object = null, backward_undo_ops: bool = false, mark_unsaved: bool = true) → void`

[editor_undo_redo_manager.cpp, строка 149](../source/editor/d1cca30b470316.html#f6)

Аргумент `merge_mode` · Перечисление `UndoRedo.MergeMode`

Создайте новое действие. После вызова выполните все вызовы `add_do_method`, `add_undo_method`, `add_do_property` и `add_undo_property`, затем зафиксируйте действие с помощью `commit_action`.
Способ объединения действий определяется аргументом `merge_mode`.
Если указан объект `custom_context`, он будет использоваться для вывода целевой истории (вместо использования первой операции).
Способ упорядочивания операций отмены в действиях определяется `backward_undo_ops`. Если `backward_undo_ops` равен `false`, параметры отмены упорядочиваются в том же порядке, в котором они были добавлены. Это означает, что первая добавленная операция будет первой отмененной.
Если `mark_unsaved` равен `false`, действие не пометит историю как несохраненную. Это полезно, например, для действий, которые изменяют выбор или настройку, которая будет сохранена автоматически. В противном случае следует оставить `true`, если действие требует сохранения пользователем или если оно может привести к потере данных, если его не сохранить.

<a id="entry-a85277e0d7d194"></a>

### `force_fixed_history() → void`

[editor_undo_redo_manager.cpp, строка 125](../source/editor/d1cca30b470316.html#f4)

Заставляет следующую операцию (например, `add_do_method`) использовать историю действия, а не угадывать ее из объекта. Иногда это необходимо, когда историю невозможно правильно определить, например, для вложенного ресурса, у которого еще нет пути.
Этот метод следует использовать только в случае крайней необходимости, в противном случае он может привести к недопустимому состоянию истории. Для большинства сложных случаев достаточно параметра `custom_context` `create_action`.

<a id="entry-19fe185dcfbeec"></a>

### `get_history_undo_redo(id: int) → UndoRedo`

[editor_undo_redo_manager.cpp, строка 58](../source/editor/d1cca30b470316.html#f1)

Модификаторы `const`

Возвращает объект [UndoRedo](type-UndoRedo.md), связанный с заданной историей `id`.
`id` выше `0` сопоставляются с открытыми вкладками сцены (но не соответствуют их порядку). `id` `0` или ниже имеют особое значение (см. `SpecialHistory`).
Лучше всего использовать с `get_object_history_id`. Этот метод предоставляется только в случае, если вам нужны более продвинутые методы [UndoRedo](type-UndoRedo.md) (но имейте в виду, что прямая работа с объектом [UndoRedo](type-UndoRedo.md) может повлиять на стабильность редактора).

<a id="entry-7456dfde6f6b35"></a>

### `get_object_history_id(object: Object) → int`

Модификаторы `const`

Возвращает идентификатор истории, выведенный из заданного `object`. Его можно использовать с `get_history_undo_redo`.

<a id="entry-3a518dd8f62a18"></a>

### `is_committing_action() → bool`

[editor_undo_redo_manager.cpp, строка 301](../source/editor/d1cca30b470316.html#f16)

Модификаторы `const`

Возвращает `true`, если [EditorUndoRedoManager](type-EditorUndoRedoManager.md) в данный момент фиксирует действие, т. е. запускает свой метод «do» или изменение свойства (см. `commit_action`).

## Сигналы

<a id="entry-be7b168e3618d7"></a>

### `history_changed()`

Генерируется при изменении списка действий в любой истории, либо при совершении действия, либо при очистке истории.

<a id="entry-7f15f344a06636"></a>

### `version_changed()`

Генерируется, когда версия истории изменилась в результате отмены или повтора вызова.

## Константы и перечисления

<a id="entry-ed21ceb292bbad"></a>

### `GLOBAL_HISTORY`

Значение `0` · Перечисление `SpecialHistory`

Глобальная история не связана с какой-либо сценой, а связана с внешними ресурсами и т. д.

<a id="entry-2d6432236924af"></a>

### `REMOTE_HISTORY`

Значение `-9` · Перечисление `SpecialHistory`

История, связанная с удаленным инспектором. Используется при редактировании в реальном времени запущенного проекта.

<a id="entry-cf8313828fc0e1"></a>

### `INVALID_HISTORY`

Значение `-99` · Перечисление `SpecialHistory`

Недопустимая "null" история. Это особое значение, не связанное ни с одним объектом.

## Реализация в исходниках

- [editor/editor_undo_redo_manager.compat.inc](../source/editor/9bc708636e2bdc.html)
- [editor/editor_undo_redo_manager.cpp](../source/editor/d1cca30b470316.html)
- [editor/editor_undo_redo_manager.h](../source/editor/f1588b135c18bf.html)
- [modules/mono/glue/GodotSharp/GodotSharpEditor/Compat.cs](../source/modules/70d9adb4e7ad93.html)
