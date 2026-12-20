# TreeItem

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TreeItem.xml)

Внутренний control для одного элемента внутри [Tree](type-Tree.md).

Один элемент элемента управления [Tree](type-Tree.md). Он может содержать другие [TreeItem](type-TreeItem.md) в качестве дочерних элементов, что позволяет ему создавать иерархию. Он также может содержать текст и кнопки. [TreeItem](type-TreeItem.md) не является [Node](type-Node.md), он является внутренним для [Tree](type-Tree.md).
Чтобы создать [TreeItem](type-TreeItem.md), используйте `Tree.create_item` или `TreeItem.create_child`. Чтобы удалить [TreeItem](type-TreeItem.md), используйте `Object.free`.
**Примечание:** Значения идентификаторов, используемые для кнопок, являются 32-битными, в отличие от [int](type-int.md), который всегда является 64-битным. Они идут от `-2147483648` до `2147483647`.

core · Создание экземпляра через ClassDB отключено

## Методы

<a id="entry-ead626f9d406f6"></a>

### `add_button(column: int, button: Texture2D, id: int = -1, disabled: bool = false, tooltip_text: String = "", description: String = "") → void`

[tree.cpp, строка 1388](../source/scene/a0ddb8fe56d1d0.html#f108)

Добавляет кнопку с [Texture2D](type-Texture2D.md) `button` в конец ячейки в столбце `column`. Параметр `id` используется для идентификации кнопки в соответствующем сигнале `Tree.button_clicked` и может отличаться от индекса кнопки. Если не указан, используется следующий доступный индекс, который можно получить, вызвав `get_button_count` непосредственно перед этим методом. При желании кнопка может быть `disabled` и иметь `tooltip_text`. `description` используется в качестве описания кнопки для вспомогательных приложений.

<a id="entry-7c2ef34e8efd7a"></a>

### `add_child(child: TreeItem) → void`

[tree.cpp, строка 977](../source/scene/a0ddb8fe56d1d0.html#f77)

Добавляет ранее не имеющий родителя [TreeItem](type-TreeItem.md) как прямой потомок этого элемента. Элемент `child` не должен быть частью какого-либо [Tree](type-Tree.md) или быть родителем какого-либо [TreeItem](type-TreeItem.md). См. также `remove_child`.

<a id="entry-00eb94ff664d8c"></a>

### `call_recursive(method: StringName) → void`

[tree.cpp, строка 1828](../source/scene/a0ddb8fe56d1d0.html#f149)

Модификаторы `vararg`

Вызывает `method` для фактического TreeItem и его потомков рекурсивно. Передайте параметры в виде списка, разделенного запятыми.

<a id="entry-a2845fe7a10a7e"></a>

### `clear_buttons() → void`

[tree.cpp, строка 1371](../source/scene/a0ddb8fe56d1d0.html#f107)

Удаляет все кнопки из всех столбцов этого элемента.

<a id="entry-e7f1364443d744"></a>

### `clear_custom_bg_color(column: int) → void`

[tree.cpp, строка 1641](../source/scene/a0ddb8fe56d1d0.html#f134)

Сбрасывает цвет фона для указанного столбца на значение по умолчанию.

<a id="entry-927e72734860b5"></a>

### `clear_custom_color(column: int) → void`

[tree.cpp, строка 1575](../source/scene/a0ddb8fe56d1d0.html#f126)

Сбрасывает цвет указанного столбца на значение по умолчанию.

<a id="entry-1de5f0edccdbae"></a>

### `create_child(index: int = -1) → TreeItem`

[tree.cpp, строка 917](../source/scene/a0ddb8fe56d1d0.html#f76)

Создает элемент и добавляет его как дочерний элемент.
Новый элемент будет вставлен как позиция `index` (значение по умолчанию `-1` означает последнюю позицию), или он будет последним дочерним элементом, если `index` больше количества дочерних элементов.

<a id="entry-49a2cf1dd8ad5f"></a>

### `deselect(column: int) → void`

[tree.cpp, строка 1366](../source/scene/a0ddb8fe56d1d0.html#f106)

Отменяет выбор указанного столбца.

<a id="entry-1c1ba7664a9427"></a>

### `erase_button(column: int, button_index: int) → void`

[tree.cpp, строка 1432](../source/scene/a0ddb8fe56d1d0.html#f113)

Удаляет кнопку с индексом `button_index` в столбце `column`.

<a id="entry-379dee84a98741"></a>

### `get_auto_translate_mode(column: int) → int`

[tree.cpp, строка 232](../source/scene/a0ddb8fe56d1d0.html#f10)

Модификаторы `const`

Перечисление результата `Node.AutoTranslateMode`

Возвращает режим автоматического перевода столбца.

<a id="entry-9d69aa4935a767"></a>

### `get_autowrap_mode(column: int) → int`

[tree.cpp, строка 463](../source/scene/a0ddb8fe56d1d0.html#f28)

Модификаторы `const`

Перечисление результата `TextServer.AutowrapMode`

Возвращает режим автопереноса текста в указанном `column`. По умолчанию это `TextServer.AUTOWRAP_OFF`.

<a id="entry-d2883fca6e4d3c"></a>

### `get_autowrap_trim_flags(column: int) → int`

[tree.cpp, строка 483](../source/scene/a0ddb8fe56d1d0.html#f30)

Модификаторы `const`

Перечисление результата `TextServer.LineBreakFlag`

Возвращает флаги обрезки автопереноса для данного `column`. По умолчанию включены `TextServer.BREAK_TRIM_START_EDGE_SPACES` и `TextServer.BREAK_TRIM_END_EDGE_SPACES`.

<a id="entry-d59c45f28eaf83"></a>

### `get_button(column: int, button_index: int) → Texture2D`

[tree.cpp, строка 1414](../source/scene/a0ddb8fe56d1d0.html#f110)

Модификаторы `const`

Возвращает [Texture2D](type-Texture2D.md) кнопки с индексом `button_index` в столбце `column`.

<a id="entry-95a9373e275571"></a>

### `get_button_by_id(column: int, id: int) → int`

[tree.cpp, строка 1445](../source/scene/a0ddb8fe56d1d0.html#f114)

Модификаторы `const`

Возвращает индекс кнопки, если в столбце `column` есть кнопка с идентификатором `id`, в противном случае возвращает -1.

<a id="entry-16754da4220b2e"></a>

### `get_button_color(column: int, id: int) → Color`

[tree.cpp, строка 1456](../source/scene/a0ddb8fe56d1d0.html#f115)

Модификаторы `const`

Возвращает цвет кнопки с идентификатором `id` в столбце `column`. Если указанная кнопка не существует, возвращает `Color.BLACK`.

<a id="entry-882173e1320d58"></a>

### `get_button_count(column: int) → int`

[tree.cpp, строка 1409](../source/scene/a0ddb8fe56d1d0.html#f109)

Модификаторы `const`

Возвращает количество кнопок в столбце `column`.

<a id="entry-80be6561c306f1"></a>

### `get_button_id(column: int, button_index: int) → int`

[tree.cpp, строка 1426](../source/scene/a0ddb8fe56d1d0.html#f112)

Модификаторы `const`

Возвращает идентификатор кнопки с индексом `button_index` в столбце `column`.

<a id="entry-316301074a920a"></a>

### `get_button_tooltip_text(column: int, button_index: int) → String`

[tree.cpp, строка 1420](../source/scene/a0ddb8fe56d1d0.html#f111)

Модификаторы `const`

Возвращает текст всплывающей подсказки для кнопки с индексом `button_index` в столбце `column`.

<a id="entry-9912320efb955b"></a>

### `get_cell_mode(column: int) → int`

[tree.cpp, строка 213](../source/scene/a0ddb8fe56d1d0.html#f8)

Модификаторы `const`

Перечисление результата `TreeItem.TreeCellMode`

Возвращает режим ячейки столбца.

<a id="entry-e837850d1376cd"></a>

### `get_child(index: int) → TreeItem`

[tree.cpp, строка 1148](../source/scene/a0ddb8fe56d1d0.html#f91)

Возвращает дочерний элемент по его `index` (см. `get_child_count`). Этот метод часто используется для итерации всех дочерних элементов элемента.
Отрицательные индексы обращаются к дочерним элементам от последнего.

<a id="entry-1a812793521d2a"></a>

### `get_child_count() → int`

[tree.cpp, строка 1170](../source/scene/a0ddb8fe56d1d0.html#f93)

Возвращает количество дочерних элементов.

<a id="entry-c6019d7c82e18d"></a>

### `get_children() → TreeItem[]`

[tree.cpp, строка 1175](../source/scene/a0ddb8fe56d1d0.html#f94)

Возвращает массив ссылок на дочерние элементы элемента.

<a id="entry-8b0454b94bcd3e"></a>

### `get_custom_bg_color(column: int) → Color`

[tree.cpp, строка 1648](../source/scene/a0ddb8fe56d1d0.html#f135)

Модификаторы `const`

Возвращает пользовательский цвет фона столбца `column`.

<a id="entry-c0784a60e344df"></a>

### `get_custom_color(column: int) → Color`

[tree.cpp, строка 1567](../source/scene/a0ddb8fe56d1d0.html#f125)

Модификаторы `const`

Возвращает пользовательский цвет столбца `column`.

<a id="entry-57b5e704b70887"></a>

### `get_custom_draw_callback(column: int) → Callable`

[tree.cpp, строка 748](../source/scene/a0ddb8fe56d1d0.html#f60)

Модификаторы `const`

Возвращает пользовательский обратный вызов столбца `column`.

<a id="entry-bd724aaecf3d81"></a>

### `get_custom_font(column: int) → Font`

[tree.cpp, строка 1595](../source/scene/a0ddb8fe56d1d0.html#f128)

Модификаторы `const`

Возвращает пользовательский шрифт, используемый для отрисовки текста в столбце `column`.

<a id="entry-d23fe4a221f9f3"></a>

### `get_custom_font_size(column: int) → int`

[tree.cpp, строка 1613](../source/scene/a0ddb8fe56d1d0.html#f130)

Модификаторы `const`

Возвращает пользовательский размер шрифта, используемый для отрисовки текста в столбце `column`.

<a id="entry-810e39e6fd1d92"></a>

### `get_custom_stylebox(column: int) → StyleBox`

[tree.cpp, строка 912](../source/scene/a0ddb8fe56d1d0.html#f75)

Модификаторы `const`

Возвращает пользовательский [StyleBox](type-StyleBox.md) для заданного столбца, используемый для отрисовки фона.

<a id="entry-7702be79cb37f1"></a>

### `get_description(column: int) → String`

[tree.cpp, строка 425](../source/scene/a0ddb8fe56d1d0.html#f24)

Модификаторы `const`

Возвращает описание заданного столбца для вспомогательных приложений.

<a id="entry-c8c5cbb6a218fb"></a>

### `get_expand_right(column: int) → bool`

[tree.cpp, строка 1705](../source/scene/a0ddb8fe56d1d0.html#f141)

Модификаторы `const`

Возвращает `true`, если задано `expand_right`.

<a id="entry-81e119679c3898"></a>

### `get_first_child() → TreeItem`

[tree.cpp, строка 1046](../source/scene/a0ddb8fe56d1d0.html#f83)

Модификаторы `const`

Возвращает первый дочерний элемент TreeItem.

<a id="entry-2506330f2d4dee"></a>

### `get_icon(column: int) → Texture2D`

[tree.cpp, строка 590](../source/scene/a0ddb8fe56d1d0.html#f42)

Модификаторы `const`

Возвращает значок указанного столбца [Texture2D](type-Texture2D.md). Ошибка, если значок не установлен.

<a id="entry-99b3910bac3020"></a>

### `get_icon_max_width(column: int) → int`

[tree.cpp, строка 660](../source/scene/a0ddb8fe56d1d0.html#f50)

Модификаторы `const`

Возвращает максимально допустимую ширину значка в указанном `column`.

<a id="entry-97e4f66ab032ff"></a>

### `get_icon_modulate(column: int) → Color`

[tree.cpp, строка 642](../source/scene/a0ddb8fe56d1d0.html#f48)

Модификаторы `const`

Возвращает [Color](type-Color.md), модулирующий значок столбца.

<a id="entry-c27645775e1607"></a>

### `get_icon_overlay(column: int) → Texture2D`

[tree.cpp, строка 608](../source/scene/a0ddb8fe56d1d0.html#f44)

Модификаторы `const`

Возвращает наложение значка указанного столбца [Texture2D](type-Texture2D.md).

<a id="entry-3b763694aa305a"></a>

### `get_icon_region(column: int) → Rect2`

[tree.cpp, строка 626](../source/scene/a0ddb8fe56d1d0.html#f46)

Модификаторы `const`

Возвращает область значка [Texture2D](type-Texture2D.md) как [Rect2](type-Rect2.md).

<a id="entry-21cb6c486411bc"></a>

### `get_index() → int`

[tree.cpp, строка 1201](../source/scene/a0ddb8fe56d1d0.html#f96)

Возвращает порядок узла в дереве. Например, если вызывается для первого дочернего элемента, позиция будет `0`.

<a id="entry-15b57d5762f843"></a>

### `get_language(column: int) → String`

[tree.cpp, строка 554](../source/scene/a0ddb8fe56d1d0.html#f38)

Модификаторы `const`

Возвращает код языка текста элемента.

<a id="entry-7450c82e5d98e2"></a>

### `get_metadata(column: int) → Variant`

[tree.cpp, строка 722](../source/scene/a0ddb8fe56d1d0.html#f57)

Модификаторы `const`

Возвращает значение метаданных, которое было установлено для указанного столбца с помощью `set_metadata`.

<a id="entry-bd6a7d8a956f47"></a>

### `get_next() → TreeItem`

[tree.cpp, строка 1019](../source/scene/a0ddb8fe56d1d0.html#f80)

Модификаторы `const`

Возвращает следующий родственный элемент TreeItem в дереве или объект `null`, если такового нет.

<a id="entry-5a1f7a9350ee6a"></a>

### `get_next_in_tree(wrap: bool = false) → TreeItem`

[tree.cpp, строка 1143](../source/scene/a0ddb8fe56d1d0.html#f90)

Возвращает следующий TreeItem в дереве (в контексте поиска в глубину) или объект `null`, если его нет.
Если включен `wrap`, метод перейдет к первому элементу в дереве при вызове для последнего элемента, в противном случае он возвращает `null`.

<a id="entry-137763df637ef3"></a>

### `get_next_visible(wrap: bool = false) → TreeItem`

[tree.cpp, строка 1124](../source/scene/a0ddb8fe56d1d0.html#f88)

Возвращает следующий видимый TreeItem в дереве (в контексте поиска в глубину) или объект `null`, если его нет.
Если включен `wrap`, метод перейдет к первому видимому элементу в дереве при вызове для последнего видимого элемента, в противном случае он возвращает `null`.

<a id="entry-2a20ed30057862"></a>

### `get_parent() → TreeItem`

[tree.cpp, строка 1042](../source/scene/a0ddb8fe56d1d0.html#f82)

Модификаторы `const`

Возвращает родительский TreeItem или объект `null`, если таковой отсутствует.

<a id="entry-1f2b3a92465def"></a>

### `get_prev() → TreeItem`

[tree.cpp, строка 1023](../source/scene/a0ddb8fe56d1d0.html#f81)

Возвращает предыдущий родственный элемент TreeItem в дереве или объект `null`, если такового нет.

<a id="entry-aee94cb4e05f76"></a>

### `get_prev_in_tree(wrap: bool = false) → TreeItem`

[tree.cpp, строка 1138](../source/scene/a0ddb8fe56d1d0.html#f89)

Возвращает предыдущий TreeItem в дереве (в контексте поиска в глубину) или объект `null`, если его нет.
Если включен `wrap`, метод будет переходить к последнему элементу в дереве при вызове для первого видимого элемента, в противном случае он возвращает `null`.

<a id="entry-10b07d8da4a303"></a>

### `get_prev_visible(wrap: bool = false) → TreeItem`

[tree.cpp, строка 1083](../source/scene/a0ddb8fe56d1d0.html#f86)

Возвращает предыдущий видимый родственный элемент TreeItem в дереве (в контексте поиска в глубину) или объект `null`, если его нет.
Если включен `wrap`, метод будет переходить к последнему видимому элементу в дереве при вызове для первого видимого элемента, в противном случае он возвращает `null`.

<a id="entry-c4a16d06625371"></a>

### `get_range(column: int) → float`

[tree.cpp, строка 686](../source/scene/a0ddb8fe56d1d0.html#f52)

Модификаторы `const`

Возвращает значение столбца `CELL_MODE_RANGE`.

<a id="entry-b15e6c857958f0"></a>

### `get_range_config(column: int) → Dictionary`

[tree.cpp, строка 710](../source/scene/a0ddb8fe56d1d0.html#f55)

Возвращает словарь, содержащий параметры диапазона для заданного столбца. Ключи: "min", "max", "step" и "expr".

<a id="entry-f6cebf88004d4d"></a>

### `get_structured_text_bidi_override(column: int) → int`

[tree.cpp, строка 518](../source/scene/a0ddb8fe56d1d0.html#f34)

Модификаторы `const`

Перечисление результата `TextServer.StructuredTextParser`

Возвращает переопределение алгоритма BiDi, установленное для этой ячейки.

<a id="entry-197e8c1f2c4835"></a>

### `get_structured_text_bidi_override_options(column: int) → Array`

[tree.cpp, строка 537](../source/scene/a0ddb8fe56d1d0.html#f36)

Модификаторы `const`

Возвращает дополнительные параметры BiDi, установленные для этой ячейки.

<a id="entry-31b4a5db6bfca1"></a>

### `get_suffix(column: int) → String`

[tree.cpp, строка 572](../source/scene/a0ddb8fe56d1d0.html#f40)

Модификаторы `const`

Получает строку суффикса, отображаемую после значения столбца.

<a id="entry-9fd971a6eecde6"></a>

### `get_text(column: int) → String`

[tree.cpp, строка 405](../source/scene/a0ddb8fe56d1d0.html#f22)

Модификаторы `const`

Возвращает текст указанного столбца.

<a id="entry-eb93368732f099"></a>

### `get_text_alignment(column: int) → int`

[tree.cpp, строка 1687](../source/scene/a0ddb8fe56d1d0.html#f139)

Модификаторы `const`

Перечисление результата `HorizontalAlignment`

Возвращает выравнивание текста указанного столбца.

<a id="entry-1949965eeafa9a"></a>

### `get_text_direction(column: int) → int`

[tree.cpp, строка 444](../source/scene/a0ddb8fe56d1d0.html#f26)

Модификаторы `const`

Перечисление результата `Control.TextDirection`

Возвращает базовое направление написания текста элемента.

<a id="entry-f3060bd769a953"></a>

### `get_text_overrun_behavior(column: int) → int`

[tree.cpp, строка 501](../source/scene/a0ddb8fe56d1d0.html#f32)

Модификаторы `const`

Перечисление результата `TextServer.OverrunBehavior`

Возвращает поведение обрезки, когда текст выходит за пределы ограничивающего прямоугольника элемента в указанном `column`. По умолчанию это `TextServer.OVERRUN_TRIM_ELLIPSIS`.

<a id="entry-6fe3ff942b8649"></a>

### `get_tooltip_text(column: int) → String`

[tree.cpp, строка 1623](../source/scene/a0ddb8fe56d1d0.html#f132)

Модификаторы `const`

Возвращает текст подсказки указанного столбца.

<a id="entry-e98a5fb7debc76"></a>

### `get_tree() → Tree`

[tree.cpp, строка 1015](../source/scene/a0ddb8fe56d1d0.html#f79)

Модификаторы `const`

Возвращает [Tree](type-Tree.md), которому принадлежит данный TreeItem.

<a id="entry-b8edf0cbdd9651"></a>

### `is_accepting_children() → bool`

[tree.cpp, строка 1732](../source/scene/a0ddb8fe56d1d0.html#f145)

Модификаторы `const`

Возвращает `true`, если этот [TreeItem](type-TreeItem.md) может принимать дочерние элементы.

<a id="entry-7d1e91ed8f991a"></a>

### `is_any_collapsed(only_visible: bool = false) → bool`

[tree.cpp, строка 824](../source/scene/a0ddb8fe56d1d0.html#f65)

Возвращает `true`, если этот [TreeItem](type-TreeItem.md) или любой из его потомков свернут.
Если `only_visible` равен `true`, он игнорирует невидимые [TreeItem](type-TreeItem.md).

<a id="entry-21eb20fb624946"></a>

### `is_button_disabled(column: int, button_index: int) → bool`

[tree.cpp, строка 1530](../source/scene/a0ddb8fe56d1d0.html#f121)

Модификаторы `const`

Возвращает `true`, если кнопка с индексом `button_index` для указанного `column` отключена.

<a id="entry-f12fe1af47da82"></a>

### `is_checked(column: int) → bool`

[tree.cpp, строка 277](../source/scene/a0ddb8fe56d1d0.html#f15)

Модификаторы `const`

Возвращает `true`, если указанный `column` установлен.

<a id="entry-37aa619f68fac3"></a>

### `is_custom_set_as_button(column: int) → bool`

[tree.cpp, строка 1669](../source/scene/a0ddb8fe56d1d0.html#f137)

Модификаторы `const`

Возвращает `true`, если ячейка была преобразована в кнопку с помощью `set_custom_as_button`.

<a id="entry-91f4015eed9109"></a>

### `is_edit_multiline(column: int) → bool`

[tree.cpp, строка 243](../source/scene/a0ddb8fe56d1d0.html#f12)

Модификаторы `const`

Возвращает `true`, если указанный `column` является многострочным редактируемым.

<a id="entry-a42ecb03b3133a"></a>

### `is_editable(column: int) → bool`

[tree.cpp, строка 1550](../source/scene/a0ddb8fe56d1d0.html#f123)

Возвращает `true`, если указанный `column` доступен для редактирования.

<a id="entry-90d82c4fe06cb2"></a>

### `is_indeterminate(column: int) → bool`

[tree.cpp, строка 282](../source/scene/a0ddb8fe56d1d0.html#f16)

Модификаторы `const`

Возвращает`true`, если указанный `column` неопределен.

<a id="entry-777fa5ef9c20ca"></a>

### `is_selectable(column: int) → bool`

[tree.cpp, строка 1324](../source/scene/a0ddb8fe56d1d0.html#f101)

Модификаторы `const`

Возвращает `true`, если указанный `column` доступен для выбора.

<a id="entry-acf0ffd090426a"></a>

### `is_selected(column: int) → bool`

[tree.cpp, строка 1329](../source/scene/a0ddb8fe56d1d0.html#f102)

Возвращает `true`, если выбран указанный `column`.

<a id="entry-55717c6b8ffaf8"></a>

### `is_visible_in_tree() → bool`

[tree.cpp, строка 863](../source/scene/a0ddb8fe56d1d0.html#f68)

Модификаторы `const`

Возвращает `true`, если `visible` равен `true` и все его предки также видны.

<a id="entry-9c55f7311483d9"></a>

### `move_after(item: TreeItem) → void`

[tree.cpp, строка 1274](../source/scene/a0ddb8fe56d1d0.html#f99)

Перемещает этот TreeItem сразу после указанного `item`.
**Примечание:** Вы не можете перейти к корню или переместить корень.

<a id="entry-4d916addeff45e"></a>

### `move_before(item: TreeItem) → void`

[tree.cpp, строка 1228](../source/scene/a0ddb8fe56d1d0.html#f98)

Перемещает этот TreeItem прямо перед указанным `item`.
**Примечание:** Вы не можете перейти к корню или переместить корень.

<a id="entry-5de03b36389987"></a>

### `propagate_check(column: int, emit_signal: bool = true) → void`

[tree.cpp, строка 287](../source/scene/a0ddb8fe56d1d0.html#f17)

Распространяет отмеченный статус этого элемента на его дочерние и родительские элементы для указанного `column`. Можно обработать элементы, затронутые вызовом этого метода, подключившись к `Tree.check_propagated_to_item`. Порядок обработки затронутых элементов следующий: элемент, вызывающий этот метод, дочерние элементы этого элемента и, наконец, родительские элементы этого элемента. Если `emit_signal` равен `false`, то `Tree.check_propagated_to_item` не будет передан.

<a id="entry-c90d23385bd814"></a>

### `remove_child(child: TreeItem) → void`

[tree.cpp, строка 1002](../source/scene/a0ddb8fe56d1d0.html#f78)

Удаляет заданный дочерний элемент [TreeItem](type-TreeItem.md) и все его дочерние элементы из [Tree](type-Tree.md). Обратите внимание, что это не освобождает элемент из памяти, поэтому его можно использовать повторно позже (см. `add_child`). Чтобы полностью удалить [TreeItem](type-TreeItem.md), используйте `Object.free`.
**Примечание:** Если вы хотите переместить дочерний элемент из одного [Tree](type-Tree.md) в другой, то вместо того, чтобы удалять и добавлять его вручную, вы можете использовать `move_before` или `move_after`.

<a id="entry-eeb4c72256cb8a"></a>

### `select(column: int, set_as_cursor: bool = true) → void`

[tree.cpp, строка 1361](../source/scene/a0ddb8fe56d1d0.html#f105)

Выбирает указанный `column`. Если `set_as_cursor` равен `true`, курсор [Tree](type-Tree.md) будет перемещен на этот элемент (имеет значение только если `Tree.select_mode` установлен в `Tree.SELECT_MULTI`).

<a id="entry-2ab103003ff0c0"></a>

### `set_accept_children(allowed: bool) → void`

[tree.cpp, строка 1728](../source/scene/a0ddb8fe56d1d0.html#f144)

Устанавливает возможность [TreeItem](type-TreeItem.md) принимать дочерние элементы.

<a id="entry-9ba5a656077e2d"></a>

### `set_auto_translate_mode(column: int, mode: int) → void`

[tree.cpp, строка 218](../source/scene/a0ddb8fe56d1d0.html#f9)

Аргумент `mode` · Перечисление `Node.AutoTranslateMode`

Устанавливает режим автоматического перевода указанного столбца на `mode`.
Все столбцы используют `Node.AUTO_TRANSLATE_MODE_INHERIT` по умолчанию, который использует тот же режим автоматического перевода, что и само [Tree](type-Tree.md).

<a id="entry-ddece226ac4bd9"></a>

### `set_autowrap_mode(column: int, autowrap_mode: int) → void`

[tree.cpp, строка 449](../source/scene/a0ddb8fe56d1d0.html#f27)

Аргумент `autowrap_mode` · Перечисление `TextServer.AutowrapMode`

Устанавливает режим автопереноса в указанном `column`. Если установлено значение, отличное от `TextServer.AUTOWRAP_OFF`, текст переносится внутрь ограничивающего прямоугольника ячейки.

<a id="entry-fb2a174e06157e"></a>

### `set_autowrap_trim_flags(column: int, flags: int) → void`

[tree.cpp, строка 468](../source/scene/a0ddb8fe56d1d0.html#f29)

Аргумент `flags` · Перечисление `TextServer.LineBreakFlag` · Битовая маска `true`

Устанавливает флаги обрезки автопереноса для данного `column`. Эти флаги управляют тем, обрезаются ли начальные и конечные пробелы в перенесённых строках. Установите `0`, чтобы отключить все обрезки.

<a id="entry-d4e8b0c0552ca1"></a>

### `set_button(column: int, button_index: int, button: Texture2D) → void`

[tree.cpp, строка 1474](../source/scene/a0ddb8fe56d1d0.html#f117)

Устанавливает кнопку указанного столбца [Texture2D](type-Texture2D.md) с индексом `button_index` в значение `button`.

<a id="entry-21cf53d17924e5"></a>

### `set_button_color(column: int, button_index: int, color: Color) → void`

[tree.cpp, строка 1504](../source/scene/a0ddb8fe56d1d0.html#f119)

Устанавливает цвет кнопки указанного столбца с индексом `button_index` на `color`.

<a id="entry-887071f0e7e085"></a>

### `set_button_description(column: int, button_index: int, description: String) → void`

[tree.cpp, строка 1489](../source/scene/a0ddb8fe56d1d0.html#f118)

Устанавливает описание кнопки заданного столбца по индексу `button_index` для вспомогательных приложений.

<a id="entry-dd106c2878c8c3"></a>

### `set_button_disabled(column: int, button_index: int, disabled: bool) → void`

[tree.cpp, строка 1516](../source/scene/a0ddb8fe56d1d0.html#f120)

Если `true`, отключает кнопку с индексом `button_index` в указанном `column`.

<a id="entry-4072cfe71122fc"></a>

### `set_button_tooltip_text(column: int, button_index: int, tooltip: String) → void`

[tree.cpp, строка 1462](../source/scene/a0ddb8fe56d1d0.html#f116)

Устанавливает текст всплывающей подсказки для кнопки с индексом `button_index` в указанном `column`.

<a id="entry-7613a1dc02e88a"></a>

### `set_cell_mode(column: int, mode: int) → void`

[tree.cpp, строка 190](../source/scene/a0ddb8fe56d1d0.html#f7)

Аргумент `mode` · Перечисление `TreeItem.TreeCellMode`

Устанавливает режим ячейки указанного столбца на `mode`. Это определяет, как ячейка отображается и редактируется.

<a id="entry-980ec4cf8bfdeb"></a>

### `set_checked(column: int, checked: bool) → void`

[tree.cpp, строка 248](../source/scene/a0ddb8fe56d1d0.html#f13)

Если `checked` равен `true`, указанный `column` отмечается. Очищает неопределенный статус столбца.

<a id="entry-9e28dd0a469ecc"></a>

### `set_collapsed_recursive(enable: bool) → void`

[tree.cpp, строка 786](../source/scene/a0ddb8fe56d1d0.html#f63)

Сворачивает или разворачивает этот [TreeItem](type-TreeItem.md) и всех его потомков.

<a id="entry-97768cb823dc1b"></a>

### `set_custom_as_button(column: int, enable: bool) → void`

[tree.cpp, строка 1656](../source/scene/a0ddb8fe56d1d0.html#f136)

Отображает ячейку с `CELL_MODE_CUSTOM` как неплоскую кнопку с [StyleBox](type-StyleBox.md).

<a id="entry-ea74b6bcc89488"></a>

### `set_custom_bg_color(column: int, color: Color, just_outline: bool = false) → void`

[tree.cpp, строка 1628](../source/scene/a0ddb8fe56d1d0.html#f133)

Задает пользовательский цвет фона для заданного столбца и определяет, следует ли использовать его только в качестве контура.
**Примечание:** Если задан пользовательский [StyleBox](type-StyleBox.md), цвет фона будет отображаться за ним.

<a id="entry-69b2a47b9ecbac"></a>

### `set_custom_color(column: int, color: Color) → void`

[tree.cpp, строка 1555](../source/scene/a0ddb8fe56d1d0.html#f124)

Устанавливает пользовательский цвет указанного столбца.

<a id="entry-3779bf17de0ae7"></a>

### `set_custom_draw(column: int, object: Object, callback: StringName) → void`

[tree.cpp, строка 729](../source/scene/a0ddb8fe56d1d0.html#f58)

Устанавливает пользовательский обратный вызов отрисовки заданного столбца на метод `callback` на `object`.
Метод с именем `callback` должен принимать два аргумента: отрисовываемый [TreeItem](type-TreeItem.md) и его положение и размер как [Rect2](type-Rect2.md).

**deprecated** Вместо этого используйте `TreeItem.set_custom_draw_callback`.

<a id="entry-16dcadfc51074b"></a>

### `set_custom_draw_callback(column: int, callback: Callable) → void`

[tree.cpp, строка 740](../source/scene/a0ddb8fe56d1d0.html#f59)

Устанавливает пользовательский обратный вызов отрисовки для данного столбца. Используйте пустой [Callable](type-Callable.md) (`Callable()`), чтобы очистить пользовательский обратный вызов. Ячейка должна находиться в `CELL_MODE_CUSTOM`, чтобы использовать эту функцию.
`callback` должен принимать два аргумента: [TreeItem](type-TreeItem.md), который отрисовывается, и его положение и размер как [Rect2](type-Rect2.md).
Чтобы рисовать пользовательское содержимое поверх стандартного стиля, используйте `Tree.get_custom_drawing_canvas_item`.

<a id="entry-02306177ba5a93"></a>

### `set_custom_font(column: int, font: Font) → void`

[tree.cpp, строка 1582](../source/scene/a0ddb8fe56d1d0.html#f127)

Устанавливает пользовательский шрифт, используемый для отрисовки текста в указанном `column`.

<a id="entry-493d9597ea9e82"></a>

### `set_custom_font_size(column: int, font_size: int) → void`

[tree.cpp, строка 1600](../source/scene/a0ddb8fe56d1d0.html#f129)

Устанавливает пользовательский размер шрифта, используемый для отрисовки текста в указанном `column`.

<a id="entry-98bb3e97ed46b5"></a>

### `set_custom_stylebox(column: int, stylebox: StyleBox) → void`

[tree.cpp, строка 906](../source/scene/a0ddb8fe56d1d0.html#f74)

Задает пользовательский [StyleBox](type-StyleBox.md) для заданного столбца, используемый для отрисовки фона.
**Примечание:** Если задан пользовательский цвет фона, [StyleBox](type-StyleBox.md) будет отрисован перед ним.

<a id="entry-7f505514a6cf13"></a>

### `set_description(column: int, description: String) → void`

[tree.cpp, строка 410](../source/scene/a0ddb8fe56d1d0.html#f23)

Задает описание заданного столбца для вспомогательных приложений.

<a id="entry-63e16dfc05c0e2"></a>

### `set_edit_multiline(column: int, multiline: bool) → void`

[tree.cpp, строка 237](../source/scene/a0ddb8fe56d1d0.html#f11)

Если `multiline` равно `true`, заданный `column` является многострочным редактируемым.
**Примечание:** Этот параметр влияет только на тип элемента управления ([LineEdit](type-LineEdit.md) или [TextEdit](type-TextEdit.md)), который отображается при редактировании столбца. Вы можете задать многострочные значения с помощью `set_text`, даже если столбец не является многострочным редактируемым.

<a id="entry-49836730f6f61d"></a>

### `set_editable(column: int, enabled: bool) → void`

[tree.cpp, строка 1537](../source/scene/a0ddb8fe56d1d0.html#f122)

Если `enabled` имеет значение `true`, указанный `column` можно редактировать.

<a id="entry-c8fd516e9dc48d"></a>

### `set_expand_right(column: int, enable: bool) → void`

[tree.cpp, строка 1692](../source/scene/a0ddb8fe56d1d0.html#f140)

Если `enable` имеет значение `true`, указанный `column` расширяется вправо.

<a id="entry-895d15c79c8c2d"></a>

### `set_icon(column: int, texture: Texture2D) → void`

[tree.cpp, строка 577](../source/scene/a0ddb8fe56d1d0.html#f41)

Устанавливает значок заданной ячейки [Texture2D](type-Texture2D.md). Если ячейка находится в режиме `CELL_MODE_ICON`, значок отображается в центре ячейки. В противном случае значок отображается перед текстом ячейки. `CELL_MODE_RANGE` не отображает значок.

<a id="entry-d39b908e73e9b7"></a>

### `set_icon_max_width(column: int, width: int) → void`

[tree.cpp, строка 647](../source/scene/a0ddb8fe56d1d0.html#f49)

Устанавливает максимально допустимую ширину значка в указанном `column`. Это ограничение применяется поверх размера значка по умолчанию и поверх `Tree.icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-faa5396387b683"></a>

### `set_icon_modulate(column: int, modulate: Color) → void`

[tree.cpp, строка 631](../source/scene/a0ddb8fe56d1d0.html#f47)

Изменяет цвет значка указанного столбца с помощью `modulate`.

<a id="entry-f2f4d6f0b25193"></a>

### `set_icon_overlay(column: int, texture: Texture2D) → void`

[tree.cpp, строка 595](../source/scene/a0ddb8fe56d1d0.html#f43)

Устанавливает наложение значка заданной ячейки [Texture2D](type-Texture2D.md). Ячейка должна находиться в режиме `CELL_MODE_ICON`, а значок должен быть установлен. Наложение рисуется поверх значка, в нижнем левом углу.

<a id="entry-d61101373794a5"></a>

### `set_icon_region(column: int, region: Rect2) → void`

[tree.cpp, строка 613](../source/scene/a0ddb8fe56d1d0.html#f45)

Задает область текстуры значка указанного столбца.

<a id="entry-f97dcfd1d2e50c"></a>

### `set_indeterminate(column: int, indeterminate: bool) → void`

[tree.cpp, строка 262](../source/scene/a0ddb8fe56d1d0.html#f14)

Если `indeterminate` равно `true`, данный `column` помечается как неопределенный.
**Примечание:** Если установить `true` из `false`, то столбец очищается от проверенного статуса.

<a id="entry-4e71fa065f0c36"></a>

### `set_language(column: int, language: String) → void`

[tree.cpp, строка 542](../source/scene/a0ddb8fe56d1d0.html#f37)

Устанавливает языковой код текста в указанном столбце `column` на `language`. Это используется для алгоритмов переноса строк и формирования текста. Если `language` пустое значение, используется текущая локаль.

<a id="entry-64535033375a13"></a>

### `set_metadata(column: int, meta: Variant) → void`

[tree.cpp, строка 717](../source/scene/a0ddb8fe56d1d0.html#f56)

Устанавливает значение метаданных для указанного столбца, которое может быть получено позже с помощью `get_metadata`. Это может быть использовано, например, для хранения ссылки на исходные данные.

<a id="entry-186b7c45e9e907"></a>

### `set_range(column: int, value: float) → void`

[tree.cpp, строка 665](../source/scene/a0ddb8fe56d1d0.html#f51)

Устанавливает значение столбца `CELL_MODE_RANGE`.

<a id="entry-d8607d139912ea"></a>

### `set_range_config(column: int, min: float, max: float, step: float, expr: bool = false) → void`

[tree.cpp, строка 696](../source/scene/a0ddb8fe56d1d0.html#f54)

Устанавливает диапазон допустимых значений для столбца. Столбец должен находиться в режиме `CELL_MODE_RANGE`.
Если `expr` равен `true`, ползунок режима редактирования будет использовать экспоненциальную шкалу, как и в случае с `Range.exp_edit`.

<a id="entry-561b9642180700"></a>

### `set_selectable(column: int, selectable: bool) → void`

[tree.cpp, строка 1319](../source/scene/a0ddb8fe56d1d0.html#f100)

Если `selectable` равно `true`, то указанный `column` можно выбрать.

<a id="entry-ab2f310be4e758"></a>

### `set_structured_text_bidi_override(column: int, parser: int) → void`

[tree.cpp, строка 506](../source/scene/a0ddb8fe56d1d0.html#f33)

Аргумент `parser` · Перечисление `TextServer.StructuredTextParser`

Установить переопределение алгоритма BiDi для структурированного текста. Действует для ячеек, отображающих текст.

<a id="entry-8a6ed2f28dd303"></a>

### `set_structured_text_bidi_override_options(column: int, args: Array) → void`

[tree.cpp, строка 523](../source/scene/a0ddb8fe56d1d0.html#f35)

Установить дополнительные параметры для переопределения BiDi. Действует для ячеек, отображающих текст.

<a id="entry-96c570f5801e4b"></a>

### `set_suffix(column: int, text: String) → void`

[tree.cpp, строка 559](../source/scene/a0ddb8fe56d1d0.html#f39)

Задает строку, которая будет отображаться после значения столбца (например, аббревиатуру единицы измерения).

<a id="entry-cb0afa383849c9"></a>

### `set_text(column: int, text: String) → void`

[tree.cpp, строка 365](../source/scene/a0ddb8fe56d1d0.html#f21)

Устанавливает текстовое значение указанного столбца.

<a id="entry-99a4096c78b763"></a>

### `set_text_alignment(column: int, text_alignment: int) → void`

[tree.cpp, строка 1674](../source/scene/a0ddb8fe56d1d0.html#f138)

Аргумент `text_alignment` · Перечисление `HorizontalAlignment`

Устанавливает выравнивание текста указанного столбца на `text_alignment`.

<a id="entry-82ebb7075fbdf3"></a>

### `set_text_direction(column: int, direction: int) → void`

[tree.cpp, строка 430](../source/scene/a0ddb8fe56d1d0.html#f25)

Аргумент `direction` · Перечисление `Control.TextDirection`

Устанавливает базовое направление написания текста элемента.

<a id="entry-1e35a95a2d01a5"></a>

### `set_text_overrun_behavior(column: int, overrun_behavior: int) → void`

[tree.cpp, строка 488](../source/scene/a0ddb8fe56d1d0.html#f31)

Аргумент `overrun_behavior` · Перечисление `TextServer.OverrunBehavior`

Устанавливает поведение обрезки, когда текст выходит за пределы ограничивающего прямоугольника элемента в указанном `column`.

<a id="entry-d9aa17ca83b0a0"></a>

### `set_tooltip_text(column: int, tooltip: String) → void`

[tree.cpp, строка 1618](../source/scene/a0ddb8fe56d1d0.html#f131)

Задает текст подсказки для указанного столбца.

<a id="entry-131e3a787383e0"></a>

### `uncollapse_tree() → void`

[tree.cpp, строка 880](../source/scene/a0ddb8fe56d1d0.html#f71)

Разворачивает все [TreeItem](type-TreeItem.md), необходимые для отображения этого [TreeItem](type-TreeItem.md), т.е. все предки [TreeItem](type-TreeItem.md).

## Свойства

<a id="entry-0b0bdd44f111a8"></a>

### `collapsed`

Тип `bool` · Запись `set_collapsed` · Чтение `is_collapsed`

Если `true`, TreeItem сворачивается.

<a id="entry-258a8eeeee1a68"></a>

### `custom_minimum_height`

Тип `int` · Запись `set_custom_minimum_height` · Чтение `get_custom_minimum_height`

Минимальная высота, заданная пользователем.

<a id="entry-d1b83c6039d0d1"></a>

### `disable_folding`

Тип `bool` · Запись `set_disable_folding` · Чтение `is_folding_disabled`

Если `true`, сворачивание для этого TreeItem отключено.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible`

Если `true`, [TreeItem](type-TreeItem.md) виден (по умолчанию).
Обратите внимание, что если [TreeItem](type-TreeItem.md) установлен как невидимый, ни один из его дочерних элементов также не будет виден.

## Константы и перечисления

<a id="entry-5a4c00d0c06191"></a>

### `CELL_MODE_STRING`

Значение `0` · Перечисление `TreeCellMode`

Ячейка показывает строковую метку, опционально со значком. Если текст редактируемый, его можно редактировать с помощью [LineEdit](type-LineEdit.md) или всплывающего окна [TextEdit](type-TextEdit.md), если используется `set_edit_multiline`.

<a id="entry-3390b40aca5e80"></a>

### `CELL_MODE_CHECK`

Значение `1` · Перечисление `TreeCellMode`

Ячейка показывает флажок, опционально с текстом и значком. Флажок можно нажать, отпустить или сделать неопределенным (через `set_indeterminate`). Флажок нельзя нажать, если ячейка не является редактируемой.

<a id="entry-7d1134a12fc264"></a>

### `CELL_MODE_RANGE`

Значение `2` · Перечисление `TreeCellMode`

Ячейка показывает числовой диапазон. Если он доступен для редактирования, его можно редактировать с помощью ползунка диапазона. Используйте `set_range` для установки значения и `set_range_config` для настройки диапазона.
Эту ячейку также можно использовать в режиме раскрывающегося списка текста, когда вы назначаете текст с помощью `set_text`. Разделяйте параметры запятыми, например, `"Option1,Option2,Option3"`.

<a id="entry-da2360d63113f5"></a>

### `CELL_MODE_ICON`

Значение `3` · Перечисление `TreeCellMode`

Ячейка показывает значок. Его нельзя редактировать или отображать текст. Значок всегда находится в центре ячейки.

<a id="entry-d7a874f97bccc5"></a>

### `CELL_MODE_CUSTOM`

Значение `4` · Перечисление `TreeCellMode`

Ячейка отображается как нажимаемая кнопка. Она будет отображать стрелку, похожую на [OptionButton](type-OptionButton.md), но не имеет раскрывающегося списка (для этого вы можете использовать `CELL_MODE_RANGE`). Нажатие кнопки испускает сигнал `Tree.item_edited`. Кнопка по умолчанию плоская, вы можете использовать `set_custom_as_button`, чтобы отобразить ее с [StyleBox](type-StyleBox.md).
Этот режим также поддерживает пользовательское рисование с помощью `set_custom_draw_callback`.

## Дополнительные методы в дампе Windows

<a id="entry-83d613baea8fe9"></a>

### `set_collapsed(enable: bool) → void`

[tree.cpp, строка 754](../source/scene/a0ddb8fe56d1d0.html#f61)

Записывает значение свойства `collapsed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-df2005ecda4ea5"></a>

### `is_collapsed() → bool`

[tree.cpp, строка 782](../source/scene/a0ddb8fe56d1d0.html#f62)

Возвращает значение свойства `collapsed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4e762183715c9a"></a>

### `set_visible(enable: bool) → void`

[tree.cpp, строка 837](../source/scene/a0ddb8fe56d1d0.html#f66)

Записывает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-925fb636226aab"></a>

### `is_visible() → bool`

[tree.cpp, строка 859](../source/scene/a0ddb8fe56d1d0.html#f67)

Возвращает значение свойства `visible`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-edff2539433d04"></a>

### `set_custom_minimum_height(height: int) → void`

[tree.cpp, строка 888](../source/scene/a0ddb8fe56d1d0.html#f72)

Записывает значение свойства `custom_minimum_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b9367f11bd1cf6"></a>

### `get_custom_minimum_height() → int`

[tree.cpp, строка 902](../source/scene/a0ddb8fe56d1d0.html#f73)

Возвращает значение свойства `custom_minimum_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efe7e1a5eff7dc"></a>

### `set_disable_folding(disable: bool) → void`

[tree.cpp, строка 1710](../source/scene/a0ddb8fe56d1d0.html#f142)

Записывает значение свойства `disable_folding`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70b650283c6763"></a>

### `is_folding_disabled() → bool`

[tree.cpp, строка 1724](../source/scene/a0ddb8fe56d1d0.html#f143)

Возвращает значение свойства `disable_folding`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/tree.compat.inc](../source/scene/72e8c12027d06e.html)
- [scene/gui/tree.cpp](../source/scene/a0ddb8fe56d1d0.html)
- [scene/gui/tree.h](../source/scene/bb61d960a34043.html)
