# EditorProperty

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorProperty.xml)

Пользовательский элемент управления для редактирования свойств, который можно добавить в [EditorInspector](type-EditorInspector.md).

Пользовательский элемент управления для редактирования свойств, который можно добавить в [EditorInspector](type-EditorInspector.md). Он добавляется через [EditorInspectorPlugin](type-EditorInspectorPlugin.md).

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-9813f9f8a79c76"></a>

### `_set_read_only(read_only: bool) → void`

[editor_inspector.cpp, строка 859](../source/editor/08daa5bbb37598.html#f17)

Модификаторы `virtual`

Вызывается при изменении статуса свойства «только для чтения». Может использоваться для изменения пользовательских элементов управления в состояние «только для чтения» или «изменяемое».

<a id="entry-b6992ce1e24f8d"></a>

### `_update_property() → void`

Модификаторы `virtual`

При вызове этой виртуальной функции вам необходимо обновить свой редактор.

<a id="entry-e9f2cd2c73a888"></a>

### `add_focusable(control: Control) → void`

[editor_inspector.cpp, строка 1071](../source/editor/08daa5bbb37598.html#f41)

Если какой-либо из добавленных элементов управления может получить фокус клавиатуры, добавьте его здесь. Это гарантирует, что фокус будет восстановлен при обновлении инспектора.

<a id="entry-c6d0a516abe771"></a>

### `deselect() → void`

[editor_inspector.cpp, строка 1108](../source/editor/08daa5bbb37598.html#f44)

Рисовать свойство как не выбранное. Используется инспектором.

<a id="entry-d81984a832d754"></a>

### `emit_changed(property: StringName, value: Variant, field: StringName = &"", changing: bool = false) → void`

[editor_inspector.cpp, строка 297](../source/editor/08daa5bbb37598.html#f6)

Если одно или несколько свойств изменились, это должно быть вызвано. `field` используется в случае, если ваш редактор может изменять поля по отдельности (например, Vector3.x). Аргумент `changing` позволяет избежать запроса редактора на обновление этого свойства (оставьте как `false`, если не уверены).

<a id="entry-8f930b809945fd"></a>

### `get_edited_object() → Object`

[editor_inspector.cpp, строка 806](../source/editor/08daa5bbb37598.html#f10)

Возвращает отредактированный объект.
**Примечание:** Этот метод может вернуть `null`, если редактор еще не был связан со свойством. Однако в `_update_property` и `_set_read_only` это значение *гарантированно* не будет `null`.

<a id="entry-17156f04ac5eda"></a>

### `get_edited_property() → StringName`

[editor_inspector.cpp, строка 810](../source/editor/08daa5bbb37598.html#f11)

Модификаторы `const`

Возвращает отредактированное свойство. Если ваш редактор предназначен для одного свойства (добавленного через `EditorInspectorPlugin._parse_property`), то это вернет свойство.
**Примечание:** Этот метод может вернуть `null`, если редактор еще не был связан со свойством. Однако в `_update_property` и `_set_read_only` это значение *гарантированно* не будет `null`.

<a id="entry-57c3f995d478b1"></a>

### `is_selected() → bool`

[editor_inspector.cpp, строка 1114](../source/editor/08daa5bbb37598.html#f45)

Модификаторы `const`

Возвращает `true`, если свойство нарисовано как выбранное. Используется инспектором.

<a id="entry-2b274c16f3dae5"></a>

### `select(focusable: int = -1) → void`

[editor_inspector.cpp, строка 1089](../source/editor/08daa5bbb37598.html#f43)

Свойство рисования выбрано. Используется инспектором.

<a id="entry-07ea10d9073131"></a>

### `set_bottom_editor(editor: Control) → void`

[editor_inspector.cpp, строка 1322](../source/editor/08daa5bbb37598.html#f55)

Размещает элемент управления `editor` под меткой свойства. Элемент управления должен быть предварительно добавлен с помощью `Node.add_child`.

<a id="entry-11e85075f7fb05"></a>

### `set_label_reference(control: Control) → void`

[editor_inspector.cpp, строка 1310](../source/editor/08daa5bbb37598.html#f53)

Используется инспектором, задает элемент управления, который будет использоваться в качестве эталона для расчета размера этикетки.

<a id="entry-f9f35d96131733"></a>

### `set_object_and_property(object: Object, property: StringName) → void`

[editor_inspector.cpp, строка 1433](../source/editor/08daa5bbb37598.html#f74)

Назначает объект и свойство для редактирования.

<a id="entry-b89605be82c65b"></a>

### `update_property() → void`

[editor_inspector.cpp, строка 855](../source/editor/08daa5bbb37598.html#f16)

Принудительно обновляет отображение свойств.

## Свойства

<a id="entry-98e2afb8bb7f1d"></a>

### `checkable`

Тип `bool` · Запись `set_checkable` · Чтение `is_checkable` · По умолчанию `false`

Используется инспектором, устанавливается в `true`, когда свойство можно проверить.

<a id="entry-a371754e4f8362"></a>

### `checked`

Тип `bool` · Запись `set_checked` · Чтение `is_checked` · По умолчанию `false`

Используется инспектором, устанавливается в `true` при проверке свойства.

<a id="entry-38521e173ea35b"></a>

### `deletable`

Тип `bool` · Запись `set_deletable` · Чтение `is_deletable` · По умолчанию `false`

Используется инспектором, устанавливается в `true`, когда свойство может быть удалено пользователем.

<a id="entry-bc9c0ce3d603c5"></a>

### `draw_background`

Тип `bool` · Запись `set_draw_background` · Чтение `is_draw_background` · По умолчанию `true`

Используется инспектором, устанавливается в `true` при прорисовке фона свойства.

<a id="entry-4a07928a5846de"></a>

### `draw_label`

Тип `bool` · Запись `set_draw_label` · Чтение `is_draw_label` · По умолчанию `true`

Используется инспектором, устанавливается в `true` при рисовании метки свойства.

<a id="entry-f8ff9d9859130b"></a>

### `draw_warning`

Тип `bool` · Запись `set_draw_warning` · Чтение `is_draw_warning` · По умолчанию `false`

Используется инспектором, устанавливается в `true`, когда свойство отображается с предупреждающим цветом темы редактора. Используется для редактируемых дочерних свойств.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `3`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для EditorProperty.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-71a5be93be70be"></a>

### `keying`

Тип `bool` · Запись `set_keying` · Чтение `is_keying` · По умолчанию `false`

Используется инспектором, устанавливается в `true`, когда свойство может добавлять ключи для анимации.

<a id="entry-c2979f897c67c8"></a>

### `label`

Тип `String` · Запись `set_label` · Чтение `get_label` · По умолчанию `""`

Установите это свойство, чтобы изменить метку (если вы хотите ее отобразить).

<a id="entry-3dceb1e02d3e56"></a>

### `name_split_ratio`

Тип `float` · Запись `set_name_split_ratio` · Чтение `get_name_split_ratio` · По умолчанию `0.5`

Соотношение распределения пространства между меткой и полем редактирования.

<a id="entry-53abd37a40af80"></a>

### `read_only`

Тип `bool` · Запись `set_read_only` · Чтение `is_read_only` · По умолчанию `false` · keywords `enabled, disabled, editable`

Используется инспектором, устанавливается в `true`, когда свойство доступно только для чтения.

<a id="entry-12eeecdfe56244"></a>

### `selectable`

Тип `bool` · Запись `set_selectable` · Чтение `is_selectable` · По умолчанию `true`

Используется инспектором, устанавливается в `true`, когда свойство можно выбрать.

<a id="entry-86a7b2e5ec9879"></a>

### `use_folding`

Тип `bool` · Запись `set_use_folding` · Чтение `is_using_folding` · По умолчанию `false`

Используется инспектором, устанавливается в `true`, когда свойство использует свертывание.

## Сигналы

<a id="entry-80da3e6c4a4c8b"></a>

### `multiple_properties_changed(properties: PackedStringArray, value: Array)`

Выдайте его, если хотите, чтобы несколько свойств были изменены одновременно. Не используйте, если добавлено через `EditorInspectorPlugin._parse_property`.

<a id="entry-5adbeb3c54fb8f"></a>

### `object_id_selected(property: StringName, id: int)`

Используется субинспекторами. Выдает его, если выбранным был идентификатор объекта.

<a id="entry-fb0a0555562e3b"></a>

### `property_can_revert_changed(property: StringName, can_revert: bool)`

Генерируется, когда изменилась возможность возврата (т. е. имеет ли свойство значение, отличное от значения по умолчанию, и поэтому отображается со значком возврата).

<a id="entry-a0fd346ea4f8c6"></a>

### `property_changed(property: StringName, value: Variant, field: StringName, changing: bool)`

Не вызывайте его вручную, вместо этого используйте метод `emit_changed`.

<a id="entry-cd35b5b3fbee0a"></a>

### `property_checked(property: StringName, checked: bool)`

Выдается при проверке свойства. Используется внутри.

<a id="entry-7993bd42e8ec3a"></a>

### `property_deleted(property: StringName)`

Выдается при удалении свойства. Используется внутри.

<a id="entry-ebf1191127ca71"></a>

### `property_favorited(property: StringName, favorited: bool)`

Используйте его, если вы хотите отметить свойство как избранное и отобразить его в верхней части инспектора.

<a id="entry-aea9d225ede001"></a>

### `property_keyed(property: StringName)`

Выдайте его, если вы хотите добавить это значение в качестве ключа анимации (сначала проверьте, включено ли ключевое воздействие).

<a id="entry-5cd814795af19b"></a>

### `property_keyed_with_value(property: StringName, value: Variant)`

Используйте его, если вы хотите присвоить свойству ключ с одним значением.

<a id="entry-3ed8bbd21b3ab6"></a>

### `property_overridden()`

Выдает при запросе переопределения настроек для текущего проекта.

<a id="entry-bf38f80fe85e74"></a>

### `property_pinned(property: StringName, pinned: bool)`

Выдайте его, если вы хотите пометить (или снять пометку) значение свойства для сохранения независимо от того, равно ли оно значению по умолчанию.
Значение по умолчанию — это то, которое свойство получит, когда узел только что инстанцируется, и может быть получено из родительской сцены в цепочке наследования/инстанцирования, скрипта или встроенного класса.

<a id="entry-5891e7c9756d32"></a>

### `resource_selected(path: String, resource: Resource)`

Если вы хотите, чтобы подресурс был отредактирован, отправьте этот сигнал вместе с ресурсом.

<a id="entry-f9b5375d93effd"></a>

### `selected(path: String, focusable_idx: int)`

Выдается при выборе. Используется внутри.

## Дополнительные методы в дампе Windows

<a id="entry-cb3327ce518905"></a>

### `set_label(text: String) → void`

[editor_inspector.cpp, строка 797](../source/editor/08daa5bbb37598.html#f8)

Записывает значение свойства `label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aaf10672d44955"></a>

### `get_label() → String`

[editor_inspector.cpp, строка 802](../source/editor/08daa5bbb37598.html#f9)

Возвращает значение свойства `label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b93fe7f08ae82a"></a>

### `set_read_only(read_only: bool) → void`

[editor_inspector.cpp, строка 862](../source/editor/08daa5bbb37598.html#f18)

Записывает значение свойства `read_only`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3be780a75a3929"></a>

### `is_read_only() → bool`

[editor_inspector.cpp, строка 870](../source/editor/08daa5bbb37598.html#f19)

Возвращает значение свойства `read_only`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1a21a13265b85"></a>

### `set_draw_label(draw_label: bool) → void`

[editor_inspector.cpp, строка 991](../source/editor/08daa5bbb37598.html#f26)

Записывает значение свойства `draw_label`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-151757298689a6"></a>

### `is_draw_label() → bool`

[editor_inspector.cpp, строка 997](../source/editor/08daa5bbb37598.html#f27)

Возвращает значение свойства `draw_label`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d412596f256207"></a>

### `set_draw_background(draw_background: bool) → void`

[editor_inspector.cpp, строка 1001](../source/editor/08daa5bbb37598.html#f28)

Записывает значение свойства `draw_background`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-17f638787f21c2"></a>

### `is_draw_background() → bool`

[editor_inspector.cpp, строка 1006](../source/editor/08daa5bbb37598.html#f29)

Возвращает значение свойства `draw_background`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1647f2135866ed"></a>

### `set_checkable(checkable: bool) → void`

[editor_inspector.cpp, строка 1010](../source/editor/08daa5bbb37598.html#f30)

Записывает значение свойства `checkable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-af28187910390f"></a>

### `is_checkable() → bool`

[editor_inspector.cpp, строка 1016](../source/editor/08daa5bbb37598.html#f31)

Возвращает значение свойства `checkable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2deaae60dfdf88"></a>

### `set_checked(checked: bool) → void`

[editor_inspector.cpp, строка 1020](../source/editor/08daa5bbb37598.html#f32)

Записывает значение свойства `checked`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7c76175c8870b1"></a>

### `is_checked() → bool`

[editor_inspector.cpp, строка 1025](../source/editor/08daa5bbb37598.html#f33)

Возвращает значение свойства `checked`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9f79d9d6d4b6a"></a>

### `set_draw_warning(draw_warning: bool) → void`

[editor_inspector.cpp, строка 1029](../source/editor/08daa5bbb37598.html#f34)

Записывает значение свойства `draw_warning`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-181e92b4fdc8d1"></a>

### `is_draw_warning() → bool`

[editor_inspector.cpp, строка 1054](../source/editor/08daa5bbb37598.html#f39)

Возвращает значение свойства `draw_warning`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-65eb8e0f638755"></a>

### `set_keying(keying: bool) → void`

[editor_inspector.cpp, строка 1034](../source/editor/08daa5bbb37598.html#f35)

Записывает значение свойства `keying`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dd428a04de0d08"></a>

### `is_keying() → bool`

[editor_inspector.cpp, строка 1050](../source/editor/08daa5bbb37598.html#f38)

Возвращает значение свойства `keying`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef99de65559b66"></a>

### `set_deletable(deletable: bool) → void`

[editor_inspector.cpp, строка 1040](../source/editor/08daa5bbb37598.html#f36)

Записывает значение свойства `deletable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c536847c80d1a5"></a>

### `is_deletable() → bool`

[editor_inspector.cpp, строка 1046](../source/editor/08daa5bbb37598.html#f37)

Возвращает значение свойства `deletable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e7f3b612e66b84"></a>

### `set_selectable(selectable: bool) → void`

[editor_inspector.cpp, строка 1401](../source/editor/08daa5bbb37598.html#f67)

Записывает значение свойства `selectable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff39a14ef4b394"></a>

### `is_selectable() → bool`

[editor_inspector.cpp, строка 1405](../source/editor/08daa5bbb37598.html#f68)

Возвращает значение свойства `selectable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9e2b1c67cafd9"></a>

### `set_use_folding(use_folding: bool) → void`

[editor_inspector.cpp, строка 1384](../source/editor/08daa5bbb37598.html#f62)

Записывает значение свойства `use_folding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-40e38ee2455dbe"></a>

### `is_using_folding() → bool`

[editor_inspector.cpp, строка 1388](../source/editor/08daa5bbb37598.html#f63)

Возвращает значение свойства `use_folding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-faf8c9707a6a95"></a>

### `set_name_split_ratio(ratio: float) → void`

[editor_inspector.cpp, строка 1409](../source/editor/08daa5bbb37598.html#f69)

Записывает значение свойства `name_split_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bf86ac8d11ecf2"></a>

### `get_name_split_ratio() → float`

[editor_inspector.cpp, строка 1413](../source/editor/08daa5bbb37598.html#f70)

Возвращает значение свойства `name_split_ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/inspector/editor_inspector.cpp](../source/editor/08daa5bbb37598.html)
- [editor/inspector/editor_inspector.h](../source/editor/3ef2d1262ff3b4.html)
