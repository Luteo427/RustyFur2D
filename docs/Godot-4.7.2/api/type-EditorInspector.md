# EditorInspector

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [ScrollContainer](type-ScrollContainer.md) → [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/EditorInspector.xml)

Элемент управления, используемый для редактирования свойств объекта.

Это элемент управления, реализующий редактирование свойств в диалоговых окнах настроек редактора, панели инспектора и т. д. Чтобы получить [EditorInspector](type-EditorInspector.md), используемый в панели инспектора редактора, используйте `EditorInterface.get_inspector`.
[EditorInspector](type-EditorInspector.md) покажет свойства в том же порядке, что и массив, возвращаемый `Object.get_property_list`.
Если имя свойства похоже на путь (т. е. содержит косые черты), [EditorInspector](type-EditorInspector.md) создаст вложенные разделы для «каталогов» по пути. Например, если свойство называется `highlighting/gdscript/node_path_color`, оно будет показано как «Node Path Color» внутри раздела «GDScript», вложенного в раздел «Highlighting».
Если свойство имеет `PROPERTY_USAGE_GROUP`, оно сгруппирует последующие свойства, имя которых начинается со строки подсказки свойства. Группа заканчивается, когда свойство не начинается с этой строки подсказки или когда начинается новая группа. Пустое имя группы фактически завершает текущую группу. [EditorInspector](type-EditorInspector.md) создаст раздел верхнего уровня для каждой группы. Например, если свойство с групповым использованием называется `Collide With`, а его строка подсказки — `collide_with_`, последующее свойство `collide_with_area` будет показано как «Area» внутри раздела «Collide With». Также есть особый случай: когда строка подсказки содержит имя свойства, это свойство также группируется. Это в основном помогает группировать такие свойства, как `font`, `font_color` и `font_size` (используя строку подсказки `font_`). 
Если свойство имеет `PROPERTY_USAGE_SUBGROUP` использование, подгруппа будет создана так же, как и группа, и для каждой подгруппы будет создан раздел второго уровня.
**Примечание:** В отличие от разделов, созданных из имен свойств, подобных путям, [EditorInspector](type-EditorInspector.md) не будет писать имя с заглавной буквы для разделов, созданных из групп. Поэтому свойства с использованием группы обычно используют имена с заглавной буквы вместо имен в стиле snake_case.

editor · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-f4874fbb03baaf"></a>

### `collapse_all_folding() → void`

[editor_inspector.cpp, строка 5392](../source/editor/08daa5bbb37598.html#f213)

Складывает все секции.

<a id="entry-ef748d944ac3c8"></a>

### `create_default_inspector(filter_line_edit: LineEdit = null) → EditorInspector`

[editor_inspector.cpp, строка 3978](../source/editor/08daa5bbb37598.html#f183)

Модификаторы `static`

Создает инспектор с той же конфигурацией, что и в панели инспектора редактора. При передаче [LineEdit](type-LineEdit.md) в `filter_line_edit` инспектор будет фильтровать свои свойства на основе `LineEdit.text` всякий раз, когда генерируется `LineEdit.text_changed`.

<a id="entry-396081b376bf4e"></a>

### `edit(object: Object) → void`

[editor_inspector.cpp, строка 5256](../source/editor/08daa5bbb37598.html#f197)

Показывает свойства указанного `object` в этом инспекторе для редактирования. Чтобы очистить инспектор, вызовите этот метод с `null`.
**Примечание:** Если вы хотите редактировать объект в главном инспекторе редактора, используйте вместо этого методы `edit_*` в [EditorInterface](type-EditorInterface.md).

<a id="entry-c8874a77cab1b7"></a>

### `expand_all_folding() → void`

[editor_inspector.cpp, строка 5404](../source/editor/08daa5bbb37598.html#f214)

Разворачивает все складывающиеся секции.

<a id="entry-0312181445f71b"></a>

### `expand_revertable() → void`

[editor_inspector.cpp, строка 5415](../source/editor/08daa5bbb37598.html#f215)

Разворачивает только те сворачиваемые разделы, которые содержат обратимое (т.е. не по умолчанию) свойство.

<a id="entry-8f930b809945fd"></a>

### `get_edited_object() → Object`

[editor_inspector.cpp, строка 5248](../source/editor/08daa5bbb37598.html#f195)

Возвращает объект, выбранный в данный момент в этом инспекторе.

<a id="entry-eb0d0cafcf35b7"></a>

### `get_selected_path() → String`

[editor_inspector.cpp, строка 4038](../source/editor/08daa5bbb37598.html#f188)

Модификаторы `const`

Получает путь к текущему выбранному свойству.

<a id="entry-07d21527fad5d0"></a>

### `instantiate_property_editor(object: Object, type: int, path: String, hint: int, hint_text: String, usage: int, wide: bool = false) → EditorProperty`

[editor_inspector.cpp, строка 3829](../source/editor/08daa5bbb37598.html#f179)

Модификаторы `static`

Аргумент `type` · Перечисление `Variant.Type`

Аргумент `hint` · Перечисление `PropertyHint`

Создает редактор свойств, который может использоваться пользовательским интерфейсом плагина для редактирования указанного свойства `object`.

## Свойства

<a id="entry-39c7c944a3215d"></a>

### `draw_focus_border`

Тип `bool` · Запись `set_draw_focus_border` · Чтение `get_draw_focus_border` · Переопределяет `ScrollContainer` · По умолчанию `true`

Свойство унаследовано от [ScrollContainer](type-ScrollContainer.md). Здесь приведено значение для EditorInspector.

Если `true`, `focus` отрисовывается, когда ScrollContainer или один из его дочерних узлов находится в фокусе.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для EditorInspector.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-01fc887e8e2c19"></a>

### `follow_focus`

Тип `bool` · Запись `set_follow_focus` · Чтение `is_following_focus` · Переопределяет `ScrollContainer` · По умолчанию `true`

Свойство унаследовано от [ScrollContainer](type-ScrollContainer.md). Здесь приведено значение для EditorInspector.

Если `true`, ScrollContainer автоматически прокрутит до сфокусированных дочерних элементов (включая косвенные дочерние элементы), чтобы убедиться, что они полностью видны.

<a id="entry-8ea8e761ea596e"></a>

### `horizontal_scroll_mode`

Тип `int` · Запись `set_horizontal_scroll_mode` · Чтение `get_horizontal_scroll_mode` · Переопределяет `ScrollContainer` · Перечисление `ScrollContainer.ScrollMode` · По умолчанию `0`

Свойство унаследовано от [ScrollContainer](type-ScrollContainer.md). Здесь приведено значение для EditorInspector.

Управляет возможностью использования горизонтальной полосы прокрутки и тем, когда она должна быть видна.

## Сигналы

<a id="entry-9d97509a09d7c7"></a>

### `edited_object_changed()`

Генерируется при изменении объекта, редактируемого инспектором.

<a id="entry-ca5941e218fddf"></a>

### `object_id_selected(id: int)`

Вызывается при нажатии кнопки Edit [Object](type-Object.md) в инспекторе. В основном используется в инспекторе дерева удаленной сцены.

<a id="entry-3ca7d27c58c731"></a>

### `property_deleted(property: String)`

Выдается при удалении свойства из инспектора.

<a id="entry-47cec82fd45636"></a>

### `property_edited(property: String)`

Выдается при редактировании свойства в инспекторе.

<a id="entry-752346225234f6"></a>

### `property_keyed(property: String, value: Variant, advance: bool)`

Вызывается, когда свойство задается в инспекторе. Свойства могут быть запрограммированы, нажав на значок «ключ» рядом со свойством, когда панель «Анимация» переключена.

<a id="entry-ff383c0acd750f"></a>

### `property_selected(property: String)`

Выдается при выборе свойства в инспекторе.

<a id="entry-97a44fd932cba0"></a>

### `property_toggled(property: String, checked: bool)`

Вызывается при переключении логического свойства в инспекторе.
**Примечание:** Этот сигнал никогда не вызывается, если включено внутреннее свойство `autoclear`. Поскольку это свойство всегда включено в инспекторе редактора, этот сигнал никогда не вызывается самим редактором.

<a id="entry-0516910b822a70"></a>

### `resource_selected(resource: Resource, path: String)`

Выдается при выборе ресурса в инспекторе.

<a id="entry-b0b3d687594e43"></a>

### `restart_requested()`

Выдается, когда свойство, требующее перезапуска для применения, редактируется в инспекторе. Используется только в настройках проекта и настройках редактора.

## Реализация в исходниках

- [editor/inspector/editor_inspector.cpp](../source/editor/08daa5bbb37598.html)
- [editor/inspector/editor_inspector.h](../source/editor/3ef2d1262ff3b4.html)
