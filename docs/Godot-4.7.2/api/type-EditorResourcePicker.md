# EditorResourcePicker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [HBoxContainer](type-HBoxContainer.md) → [BoxContainer](type-BoxContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorResourcePicker.xml)

Элемент управления редактора Godot для выбора свойств типа [Resource](type-Resource.md).

Этот узел [Control](type-Control.md) используется в доке Inspector редактора, чтобы разрешить редактирование свойств типа [Resource](type-Resource.md). Он предоставляет возможности для создания, загрузки, сохранения и преобразования ресурсов. Может использоваться с [EditorInspectorPlugin](type-EditorInspectorPlugin.md) для воссоздания того же поведения.
**Примечание:** Этот [Control](type-Control.md) не включает в себя редактор для ресурса, поскольку редактирование контролируется самим доком Inspector или под-Inspectors.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-a1c33f80e77f3f"></a>

### `_handle_menu_selected(id: int) → bool`

Модификаторы `virtual`

Этот виртуальный метод может быть реализован для обработки элементов контекстного меню, не обрабатываемых по умолчанию. См. `_set_create_options`.

<a id="entry-e9f715a7b56733"></a>

### `_set_create_options(menu_node: Object) → void`

Модификаторы `virtual`

Этот виртуальный метод вызывается при обновлении контекстного меню элемента [EditorResourcePicker](type-EditorResourcePicker.md), который можно редактировать. Реализуйте этот метод, чтобы переопределить раздел «Новый» своими собственными параметрами. `menu_node` — это ссылка на узел [PopupMenu](type-PopupMenu.md).
**Примечание:** Реализуйте `_handle_menu_selected` для обработки этих пользовательских элементов.
**Примечание:** Соответствующие встроенные параметры («Загрузить», «Копировать», «Вставить» и т. д.) автоматически добавляются в `menu_node` впоследствии, используя их жестко заданные идентификаторы, начиная с `0`. Пользовательские параметры должны использовать неконфликтующие идентификаторы для корректной обработки. Использование `id = 100 + custom_option_index` безопасно (это то, что используют элементы по умолчанию в разделе «Новый»).

<a id="entry-f6f1732cdccc82"></a>

### `get_allowed_types() → PackedStringArray`

[editor_resource_picker.cpp, строка 1149](../source/editor/9de9baf6dfbf5f.html#f32)

Модификаторы `const`

Возвращает список всех разрешенных типов и подтипов, соответствующих `base_type`. Если `base_type` пуст, возвращается пустой список.

<a id="entry-97839af28003d8"></a>

### `set_toggle_pressed(pressed: bool) → void`

[editor_resource_picker.cpp, строка 1218](../source/editor/9de9baf6dfbf5f.html#f39)

Устанавливает состояние режима переключения для главной кнопки. Работает только если `toggle_mode` установлен на `true`.

## Свойства

<a id="entry-e54ec7fc9a5723"></a>

### `base_type`

Тип `String` · Запись `set_base_type` · Чтение `get_base_type` · По умолчанию `""`

Базовый тип разрешенных типов ресурсов. Может быть списком из нескольких вариантов, разделенных запятыми.

<a id="entry-76511f7980edcb"></a>

### `editable`

Тип `bool` · Запись `set_editable` · Чтение `is_editable` · По умолчанию `true` · keywords `readonly, disabled, enabled`

Если `true`, значение можно выбрать и отредактировать.

<a id="entry-7521f1c8e2ba83"></a>

### `edited_resource`

Тип `Resource` · Запись `set_edited_resource` · Чтение `get_edited_resource`

Отредактированное значение ресурса.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · По умолчанию `false`

Если `true`, то главная кнопка с предпросмотром ресурса работает в режиме переключения. Используйте `set_toggle_pressed` для ручной установки состояния.

## Сигналы

<a id="entry-586f5f2778be4d"></a>

### `resource_changed(resource: Resource)`

Выдается при изменении значения редактируемого ресурса.

<a id="entry-6c4a0f65138bcc"></a>

### `resource_selected(resource: Resource, inspect: bool)`

Выдается, когда значение ресурса было установлено и пользователь щелкнул, чтобы изменить его. Когда `inspect` равен `true`, сигнал был вызван опцией контекстного меню «Изменить» или «Проверить».

## Дополнительные методы в дампе Windows

<a id="entry-40f263c2859b9a"></a>

### `set_base_type(base_type: String) → void`

[editor_resource_picker.cpp, строка 1122](../source/editor/9de9baf6dfbf5f.html#f30)

Записывает значение свойства `base_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3902524728d7b2"></a>

### `get_base_type() → String`

[editor_resource_picker.cpp, строка 1145](../source/editor/9de9baf6dfbf5f.html#f31)

Возвращает значение свойства `base_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dab218cb190420"></a>

### `set_edited_resource(resource: Resource) → void`

[editor_resource_picker.cpp, строка 1189](../source/editor/9de9baf6dfbf5f.html#f34)

Записывает значение свойства `edited_resource`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ede0856acf3c1c"></a>

### `get_edited_resource() → Resource`

[editor_resource_picker.cpp, строка 1206](../source/editor/9de9baf6dfbf5f.html#f36)

Возвращает значение свойства `edited_resource`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c31b7c3816e8a9"></a>

### `set_toggle_mode(enable: bool) → void`

[editor_resource_picker.cpp, строка 1210](../source/editor/9de9baf6dfbf5f.html#f37)

Записывает значение свойства `toggle_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-375acfd30f07dc"></a>

### `is_toggle_mode() → bool`

[editor_resource_picker.cpp, строка 1214](../source/editor/9de9baf6dfbf5f.html#f38)

Возвращает значение свойства `toggle_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ecc6a630175a6"></a>

### `set_editable(enable: bool) → void`

[editor_resource_picker.cpp, строка 1234](../source/editor/9de9baf6dfbf5f.html#f42)

Записывает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70a0e85d728611"></a>

### `is_editable() → bool`

[editor_resource_picker.cpp, строка 1241](../source/editor/9de9baf6dfbf5f.html#f43)

Возвращает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [editor/inspector/editor_resource_picker.cpp](../source/editor/9de9baf6dfbf5f.html)
- [editor/inspector/editor_resource_picker.h](../source/editor/0347973665f1f9.html)
