# TextEdit

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TextEdit.xml)

Многострочный текстовый редактор.

Многострочный текстовый редактор. Он также имеет ограниченные возможности для редактирования кода, такие как поддержка подсветки синтаксиса. Более продвинутые возможности для редактирования кода см. в [CodeEdit](type-CodeEdit.md).
При вводе текста можно вставлять специальные символы с использованием альтернативных кодов Unicode, OEM или Windows:
- Для ввода кодовых точек Unicode удерживайте `Alt` и введите кодовую точку на цифровой клавиатуре. Например, чтобы ввести символ `á` (U+00E1), удерживайте `Alt` и введите `+E1` на цифровой клавиатуре (начальные нули можно опустить).
- Для ввода кодовых точек OEM удерживайте `Alt` и введите код на цифровой клавиатуре. Например, чтобы ввести символ `á` (OEM 160), удерживайте `Alt` и введите `160` на цифровой клавиатуре.
- Чтобы ввести кодовые точки Windows, удерживайте `Alt` и введите код на цифровой клавиатуре. Например, чтобы ввести символ `á` (Windows 0225), удерживайте `Alt` и введите `0`, `2`, `2`, `5` на цифровой клавиатуре. Начальный ноль здесь **не** должен быть опущен, так как именно так кодовые точки Windows отличаются от кодовых точек OEM.
**Примечание:** Большинство методов viewport, caret и edit содержат аргумент `caret_index` для поддержки `caret_multiple`. Аргумент должен быть одним из следующих: `-1` для всех кареток, `0` для главной каретки или больше `0` для второстепенных кареток в порядке их создания.
**Примечание:** При удерживании `Alt` вертикальное колесо прокрутки будет прокручиваться в 5 раз быстрее, чем обычно. Это также работает в редакторе скриптов Godot.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-cd1ce1221a75d7"></a>

### `_backspace(caret_index: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что происходит, когда пользователь нажимает клавишу Backspace.

<a id="entry-590455abab7d71"></a>

### `_copy(caret_index: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что происходит, когда пользователь выполняет операцию копирования.

<a id="entry-79685df679ca75"></a>

### `_cut(caret_index: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что происходит, когда пользователь выполняет операцию вырезания.

<a id="entry-41b50aeca4b31e"></a>

### `_handle_unicode_input(unicode_char: int, caret_index: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что произойдет, когда пользователь введет предоставленный ключ `unicode_char`.

<a id="entry-84d6b963ef864e"></a>

### `_paste(caret_index: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что происходит, когда пользователь выполняет операцию вставки.

<a id="entry-74878a2b3dd854"></a>

### `_paste_primary_clipboard(caret_index: int) → void`

Модификаторы `virtual`

Переопределите этот метод, чтобы определить, что происходит, когда пользователь выполняет операцию вставки с помощью средней кнопки мыши.
**Примечание:** Этот метод реализован только в Linux.

<a id="entry-57e4b8fc8667d7"></a>

### `add_caret(line: int, column: int) → int`

[text_edit.cpp, строка 5284](../source/scene/323d72e2354159.html#f209)

Добавляет новый курсор в указанном месте. Возвращает индекс нового курсора или `-1`, если местоположение недействительно.

<a id="entry-93bee3e0d422fe"></a>

### `add_caret_at_carets(below: bool) → void`

[text_edit.cpp, строка 5360](../source/scene/323d72e2354159.html#f214)

Добавляет дополнительный каре выше или ниже каждого каретки. Если `below` равен `true`, то новый каре будет добавлен ниже и выше в противном случае.

<a id="entry-e961a7247c2b1a"></a>

### `add_gutter(at: int = -1) → void`

[text_edit.cpp, строка 6770](../source/scene/323d72e2354159.html#f306)

Зарегистрируйте новый желоб в этом [TextEdit](type-TextEdit.md). Используйте `at`, чтобы задать определенный порядок желобов. Значение `-1` добавляет желоб справа.

<a id="entry-60a5e9c375f44b"></a>

### `add_selection_for_next_occurrence() → void`

[text_edit.cpp, строка 5953](../source/scene/323d72e2354159.html#f242)

Добавляет выделение и курсор для следующего появления текущего выделения. Если активного выделения нет, выбирает слово под курсором.

<a id="entry-5fa5b5189b4a98"></a>

### `adjust_carets_after_edit(caret: int, from_line: int, from_col: int, to_line: int, to_col: int) → void`

[text_edit.cpp, строка 9129](../source/scene/323d72e2354159.html#f420)

Этот метод ничего не даёт.

**deprecated** Больше нет необходимости, поскольку методы теперь сами корректируют курсоры.

<a id="entry-8c971b5418da36"></a>

### `adjust_viewport_to_caret(caret_index: int = 0) → void`

[text_edit.cpp, строка 6700](../source/scene/323d72e2354159.html#f299)

Отрегулируйте область просмотра так, чтобы курсор был виден.

<a id="entry-9f58f106873f2d"></a>

### `apply_ime() → void`

[text_edit.cpp, строка 3716](../source/scene/323d72e2354159.html#f96)

Применяет текст из [редактора методов ввода](https://en.wikipedia.org/wiki/Input_method) (IME) к каждому курсору и закрывает IME, если он открыт.

<a id="entry-c871ab8d86ed04"></a>

### `backspace(caret_index: int = -1) → void`

[text_edit.cpp, строка 4510](../source/scene/323d72e2354159.html#f160)

Вызывается, когда пользователь нажимает клавишу backspace. Может быть переопределено с помощью `_backspace`.

<a id="entry-b790ffb9598dea"></a>

### `begin_complex_operation() → void`

[text_edit.cpp, строка 4713](../source/scene/323d72e2354159.html#f171)

Начинает многокомпонентное редактирование. Все правки будут рассматриваться как одно действие, пока не будет вызван `end_complex_operation`.

<a id="entry-97848d0d2a9ead"></a>

### `begin_multicaret_edit() → void`

[text_edit.cpp, строка 5671](../source/scene/323d72e2354159.html#f220)

Начинает редактирование для нескольких кареток. Редактирование должно быть завершено с помощью `end_multicaret_edit`. Редактирование с несколькими каретками можно использовать для редактирования текста в нескольких каретках и отложить объединение кареток до конца, чтобы индексы кареток не были затронуты немедленно. `begin_multicaret_edit` и `end_multicaret_edit` могут быть вложенными, и объединение произойдет в последнем `end_multicaret_edit`.


```
begin_complex_operation()
begin_multicaret_edit()
for i in range(get_caret_count()):
	if multicaret_edit_ignore_caret(i):
		continue
	# Logic here.
end_multicaret_edit()
end_complex_operation()
```

<a id="entry-34739eb4adac4c"></a>

### `cancel_ime() → void`

[text_edit.cpp, строка 3703](../source/scene/323d72e2354159.html#f95)

Закрывает [Редактор метода ввода](https://en.wikipedia.org/wiki/Input_method) (IME), если он открыт. Любой текст в IME будет потерян.

<a id="entry-2b10c34e261538"></a>

### `center_viewport_to_caret(caret_index: int = 0) → void`

[text_edit.cpp, строка 6724](../source/scene/323d72e2354159.html#f300)

Центрирует область просмотра на строке, на которой находится курсор редактирования. Это также сбрасывает значение `scroll_horizontal` на `0`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[text_edit.cpp, строка 3964](../source/scene/323d72e2354159.html#f132)

Выполняет полный сброс [TextEdit](type-TextEdit.md), включая историю отмен.

<a id="entry-687829997af393"></a>

### `clear_undo_history() → void`

[text_edit.cpp, строка 4879](../source/scene/323d72e2354159.html#f177)

Очищает историю отмен.

<a id="entry-ea4a821cf36bef"></a>

### `collapse_carets(from_line: int, from_column: int, to_line: int, to_column: int, inclusive: bool = false) → void`

[text_edit.cpp, строка 5508](../source/scene/323d72e2354159.html#f218)

Свернуть все каретки в указанном диапазоне в позиции `from_line` и `from_column`.
`inclusive` применяется к обоим концам.
Если `is_in_mulitcaret_edit` имеет значение `true`, свернутые каретки будут иметь значение `true` для `multicaret_edit_ignore_caret`.
`merge_overlapping_carets` будет вызван, если какие-либо каретки были свернуты.

<a id="entry-0aeba22646631d"></a>

### `copy(caret_index: int = -1) → void`

[text_edit.cpp, строка 4524](../source/scene/323d72e2354159.html#f162)

Копирует текущее выделение текста. Может быть переопределено с помощью `_copy`.

<a id="entry-e9725b807c5811"></a>

### `cut(caret_index: int = -1) → void`

[text_edit.cpp, строка 4517](../source/scene/323d72e2354159.html#f161)

Cut — текущий выбор. Может быть переопределен с помощью `_cut`.

<a id="entry-dc11ab5f3e139c"></a>

### `delete_selection(caret_index: int = -1) → void`

[text_edit.cpp, строка 6347](../source/scene/323d72e2354159.html#f262)

Удаляет выделенный текст.

<a id="entry-d70cd25d1ce38e"></a>

### `deselect(caret_index: int = -1) → void`

[text_edit.cpp, строка 6327](../source/scene/323d72e2354159.html#f261)

Отменяет текущий выбор.

<a id="entry-16cdee06ac098b"></a>

### `end_action() → void`

[text_edit.cpp, строка 4702](../source/scene/323d72e2354159.html#f169)

Отмечает конец шагов в текущем действии, начатом с помощью `start_action`.

<a id="entry-833b878b3baf70"></a>

### `end_complex_operation() → void`

[text_edit.cpp, строка 4722](../source/scene/323d72e2354159.html#f172)

Завершает многокомпонентное редактирование, начатое с помощью `begin_complex_operation`. При вызове вне сложной операции текущая операция помещается в стек отмены/повтора.

<a id="entry-38c1d303594d40"></a>

### `end_multicaret_edit() → void`

[text_edit.cpp, строка 5678](../source/scene/323d72e2354159.html#f221)

Завершает редактирование для нескольких кареток, начатое с помощью `begin_multicaret_edit`. Если это был последний `end_multicaret_edit` и был вызван `merge_overlapping_carets`, каретки будут объединены.

<a id="entry-600f38c2106de7"></a>

### `get_caret_column(caret_index: int = 0) → int`

[text_edit.cpp, строка 5810](../source/scene/323d72e2354159.html#f229)

Модификаторы `const`

Возвращает столбец, в котором находится курсор редактирования.

<a id="entry-4a0a7aec30b352"></a>

### `get_caret_count() → int`

[text_edit.cpp, строка 5352](../source/scene/323d72e2354159.html#f213)

Модификаторы `const`

Возвращает количество кареток в этом [TextEdit](type-TextEdit.md).

<a id="entry-5397483cae1cf8"></a>

### `get_caret_draw_pos(caret_index: int = 0) → Vector2`

[text_edit.cpp, строка 5709](../source/scene/323d72e2354159.html#f225)

Модификаторы `const`

Возвращает позицию отрисовки пикселя курсора.

<a id="entry-3fe04da38c5129"></a>

### `get_caret_index_edit_order() → PackedInt32Array`

[text_edit.cpp, строка 9123](../source/scene/323d72e2354159.html#f419)

Возвращает список индексов каретки в порядке их редактирования, это делается снизу вверх. Порядок редактирования относится к способу применения таких действий, как `insert_text_at_caret`.

**deprecated** Каретки больше не нужно редактировать в каком-то определенном порядке. Если каретки нужно сортировать, используйте вместо этого `get_sorted_carets`.

<a id="entry-11483a7f86d149"></a>

### `get_caret_line(caret_index: int = 0) → int`

[text_edit.cpp, строка 5775](../source/scene/323d72e2354159.html#f227)

Модификаторы `const`

Возвращает строку, на которой находится курсор редактирования.

<a id="entry-0374cc0935741f"></a>

### `get_caret_wrap_index(caret_index: int = 0) → int`

[text_edit.cpp, строка 5815](../source/scene/323d72e2354159.html#f230)

Модификаторы `const`

Возвращает индекс переноса, на котором находится курсор редактирования.

<a id="entry-d01cd9b9e09cb8"></a>

### `get_first_non_whitespace_column(line: int) → int`

[text_edit.cpp, строка 4194](../source/scene/323d72e2354159.html#f148)

Модификаторы `const`

Возвращает первый столбец, содержащий непробельный символ в указанной строке. Если есть только пробелы, возвращает количество символов.

<a id="entry-a78a7419483d77"></a>

### `get_first_visible_line() → int`

[text_edit.cpp, строка 6591](../source/scene/323d72e2354159.html#f290)

Модификаторы `const`

Возвращает первую видимую строку.

<a id="entry-838703cd91a82d"></a>

### `get_gutter_count() → int`

[text_edit.cpp, строка 6798](../source/scene/323d72e2354159.html#f308)

Модификаторы `const`

Возвращает количество зарегистрированных желобов.

<a id="entry-fa724b56c3d649"></a>

### `get_gutter_name(gutter: int) → String`

[text_edit.cpp, строка 6807](../source/scene/323d72e2354159.html#f310)

Модификаторы `const`

Возвращает имя желоба по указанному индексу.

<a id="entry-6341017ab321f9"></a>

### `get_gutter_type(gutter: int) → int`

[text_edit.cpp, строка 6823](../source/scene/323d72e2354159.html#f312)

Модификаторы `const`

Перечисление результата `TextEdit.GutterType`

Возвращает тип желоба (gutter) по указанному индексу. Жёлоба могут содержать значки, текст или пользовательские визуальные элементы.

<a id="entry-64c990771782bd"></a>

### `get_gutter_width(gutter: int) → int`

[text_edit.cpp, строка 6837](../source/scene/323d72e2354159.html#f314)

Модификаторы `const`

Возвращает имя желоба по указанному индексу.

<a id="entry-154551cb23ce76"></a>

### `get_h_scroll_bar() → HScrollBar`

[text_edit.cpp, строка 6500](../source/scene/323d72e2354159.html#f277)

Модификаторы `const`

Возвращает [HScrollBar](type-HScrollBar.md), используемый [TextEdit](type-TextEdit.md).

<a id="entry-722df043e04f82"></a>

### `get_indent_level(line: int) → int`

[text_edit.cpp, строка 4176](../source/scene/323d72e2354159.html#f147)

Модификаторы `const`

Возвращает уровень отступа указанной строки. Это количество пробелов и табуляции (tabs) в начале строки, при этом табуляция учитывает размер табуляции (см. `get_tab_size`).

<a id="entry-db2e744f4987c3"></a>

### `get_last_full_visible_line() → int`

[text_edit.cpp, строка 6634](../source/scene/323d72e2354159.html#f293)

Модификаторы `const`

Возвращает последнюю видимую строку. Используйте `get_last_full_visible_line_wrap_index` для индекса переноса.

<a id="entry-bf080bacdc7ecb"></a>

### `get_last_full_visible_line_wrap_index() → int`

[text_edit.cpp, строка 6642](../source/scene/323d72e2354159.html#f294)

Модификаторы `const`

Возвращает последний видимый индекс переноса последней видимой строки.

<a id="entry-9752e28553f387"></a>

### `get_last_unhidden_line() → int`

[text_edit.cpp, строка 4387](../source/scene/323d72e2354159.html#f155)

Модификаторы `const`

Возвращает последнюю нескрытую строку во всем [TextEdit](type-TextEdit.md).

<a id="entry-64ca680162cea6"></a>

### `get_line(line: int) → String`

[text_edit.cpp, строка 4113](../source/scene/323d72e2354159.html#f141)

Модификаторы `const`

Возвращает текст определенной строки.

<a id="entry-98f0e33ca08da0"></a>

### `get_line_background_color(line: int) → Color`

[text_edit.cpp, строка 7021](../source/scene/323d72e2354159.html#f335)

Модификаторы `const`

Возвращает пользовательский цвет фона заданной строки. Если цвет не установлен, возвращает `Color(0, 0, 0, 0)`.

<a id="entry-8901d768c0146a"></a>

### `get_line_column_at_pos(position: Vector2i, clamp_line: bool = true, clamp_column: bool = true) → Vector2i`

[text_edit.cpp, строка 5026](../source/scene/323d72e2354159.html#f188)

Модификаторы `const`

Возвращает строку и столбец в указанной позиции. В возвращаемом векторе `x` — столбец, а `y` — строка.
Если `clamp_line` — `false` и `position` находится ниже последней строки, возвращается `Vector2i(-1, -1)`.
Если `clamp_column` — `false` и `position` находится за пределами диапазона столбцов строки, возвращается `Vector2i(-1, -1)`.

<a id="entry-c0a04c25f1fbde"></a>

### `get_line_count() → int`

[text_edit.cpp, строка 4055](../source/scene/323d72e2354159.html#f137)

Модификаторы `const`

Возвращает количество строк в тексте.

<a id="entry-1783a971eabbee"></a>

### `get_line_gutter_icon(line: int, gutter: int) → Texture2D`

[text_edit.cpp, строка 6973](../source/scene/323d72e2354159.html#f329)

Модификаторы `const`

Возвращает значок, который в данный момент находится в `gutter` в `line`. Это работает только в том случае, если типом gutter является `GUTTER_TYPE_ICON` (см. `set_gutter_type`).

<a id="entry-a819f47018c14d"></a>

### `get_line_gutter_item_color(line: int, gutter: int) → Color`

[text_edit.cpp, строка 6991](../source/scene/323d72e2354159.html#f331)

Модификаторы `const`

Возвращает текущий цвет в `gutter` в `line`.

<a id="entry-bbc5cf38f3ca50"></a>

### `get_line_gutter_metadata(line: int, gutter: int) → Variant`

[text_edit.cpp, строка 6937](../source/scene/323d72e2354159.html#f325)

Модификаторы `const`

Возвращает метаданные, которые в данный момент находятся в `gutter` в `line`.

<a id="entry-0a23b99f5153bd"></a>

### `get_line_gutter_text(line: int, gutter: int) → String`

[text_edit.cpp, строка 6955](../source/scene/323d72e2354159.html#f327)

Модификаторы `const`

Возвращает текст, который в данный момент находится в `gutter` в `line`. Это работает только в том случае, если типом gutter является `GUTTER_TYPE_STRING` (см. `set_gutter_type`).

<a id="entry-fe0b2e2b746072"></a>

### `get_line_height() → int`

[text_edit.cpp, строка 4134](../source/scene/323d72e2354159.html#f144)

Модификаторы `const`

Возвращает максимальное значение высоты строки среди всех строк.
**Примечание:** На возвращаемое значение влияют `line_spacing` и `font_size`. И оно не будет меньше `1`.

<a id="entry-aba2fd024413de"></a>

### `get_line_ranges_from_carets(only_selections: bool = false, merge_adjacent: bool = true) → Vector2i[]`

[text_edit.cpp, строка 6125](../source/scene/323d72e2354159.html#f248)

Модификаторы `const`

Возвращает [Array](type-Array.md) диапазонов строк, где `x` — первая строка, а `y` — последняя строка. Все строки в этих диапазонах будут иметь курсор или будут частью выделения. Каждая строка будет частью только одного диапазона строк, даже если на ней есть несколько курсоров.
Если конечный столбец выделения (`get_selection_to_column`) находится в столбце `0`, эта строка не будет включена. Если выделение начинается на строке после окончания другого выделения, а `merge_adjacent` — `true`, или они начинаются и заканчиваются на одной строке, один диапазон строк будет включать оба выделения.

<a id="entry-6999342074e342"></a>

### `get_line_width(line: int, wrap_index: int = -1) → int`

[text_edit.cpp, строка 4127](../source/scene/323d72e2354159.html#f143)

Модификаторы `const`

Возвращает ширину в пикселях `wrap_index` в `line`.

<a id="entry-b98cce53cb135c"></a>

### `get_line_with_ime(line: int) → String`

[text_edit.cpp, строка 4120](../source/scene/323d72e2354159.html#f142)

Модификаторы `const`

Возвращает текст строки в том виде, в котором он отображается в данный момент, включая строку состава IME.

<a id="entry-27cc23e3b817b9"></a>

### `get_line_wrap_count(line: int) → int`

[text_edit.cpp, строка 6420](../source/scene/323d72e2354159.html#f268)

Модификаторы `const`

Возвращает количество переносов заданной строки.

<a id="entry-2a798f5ee29e57"></a>

### `get_line_wrap_index_at_column(line: int, column: int) → int`

[text_edit.cpp, строка 6430](../source/scene/323d72e2354159.html#f269)

Модификаторы `const`

Возвращает индекс переноса указанного столбца на указанной строке. Диапазон значений от `0` до `get_line_wrap_count`.

<a id="entry-775f02c203271f"></a>

### `get_line_wrapped_text(line: int) → PackedStringArray`

[text_edit.cpp, строка 6449](../source/scene/323d72e2354159.html#f270)

Модификаторы `const`

Возвращает массив [String](type-String.md)-ы, представляющий каждый обернутый индекс.

<a id="entry-dda6a94e946f81"></a>

### `get_local_mouse_pos() → Vector2`

[text_edit.cpp, строка 4990](../source/scene/323d72e2354159.html#f185)

Модификаторы `const`

Возвращает локальное положение мыши, скорректированное с учетом направления текста.

<a id="entry-0ae61e3a25ca1b"></a>

### `get_menu() → PopupMenu`

[text_edit.cpp, строка 4546](../source/scene/323d72e2354159.html#f165)

Модификаторы `const`

Возвращает [PopupMenu](type-PopupMenu.md) этого [TextEdit](type-TextEdit.md). По умолчанию это меню отображается при щелчке правой кнопкой мыши по [TextEdit](type-TextEdit.md).
Вы можете добавлять пользовательские пункты меню или удалять стандартные. Убедитесь, что ваши идентификаторы не конфликтуют со стандартными (см. `MenuItems`). Например:



```gdscript
func _ready():
	var menu = get_menu()
	# Удалить все элементы после "Redo".
	menu.item_count = menu.get_item_index(MENU_REDO) + 1
	# Добавить пользовательские элементы.
	menu.add_separator()
	menu.add_item("Insert Date", MENU_MAX + 1)
	#Подключить обратный звонок.
	menu.id_pressed.connect(_on_item_pressed)

func _on_item_pressed(id):
	if id == MENU_MAX + 1:
		insert_text_at_caret(Time.get_date_string_from_system())
```




```csharp
public override void _Ready()
{
	var menu = GetMenu();
	// Удалить все элементы после "Redo".
	menu.ItemCount = menu.GetItemIndex(TextEdit.MenuItems.Redo) + 1;
	// Добавить пользовательские элементы.
	menu.AddSeparator();
	menu.AddItem("Insert Date", TextEdit.MenuItems.Max + 1);
	// Подключить обратный звонок.
	menu.IdPressed += OnItemPressed;
}

public void OnItemPressed(int id)
{
	if (id == TextEdit.MenuItems.Max + 1)
	{
		InsertTextAtCaret(Time.GetDateStringFromSystem());
	}
}
```



**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любого из его дочерних элементов, используйте их свойство `Window.visible`.

<a id="entry-381e88eb1ec7ff"></a>

### `get_minimap_line_at_pos(position: Vector2i) → int`

[text_edit.cpp, строка 5138](../source/scene/323d72e2354159.html#f192)

Модификаторы `const`

Возвращает эквивалентную строку миникарты в `position`.

<a id="entry-123ccb389ace73"></a>

### `get_minimap_visible_lines() → int`

[text_edit.cpp, строка 6765](../source/scene/323d72e2354159.html#f305)

Модификаторы `const`

Возвращает количество линий, которые могут быть нарисованы на мини-карте.

<a id="entry-0742343e17c342"></a>

### `get_next_composite_character_column(line: int, column: int) → int`

[text_edit.cpp, строка 6255](../source/scene/323d72e2354159.html#f254)

Модификаторы `const`

Возвращает правильный столбец в конце составного символа, например ❤️‍🩹 (исцеляющее сердце; Unicode: `U+2764 U+FE0F U+200D U+1FA79`), который состоит из более чем одной кодовой точки Unicode, если каретка находится в начале составного символа. Также возвращает правильный столбец с кареткой в середине графемы и для несоставных символов.
**Примечание:** Для проверки местоположения каретки используйте `get_next_composite_character_column(get_caret_line(), get_caret_column())`

<a id="entry-ec80ddda03cc00"></a>

### `get_next_visible_line_index_offset_from(line: int, wrap_index: int, visible_amount: int) → Vector2i`

[text_edit.cpp, строка 4437](../source/scene/323d72e2354159.html#f157)

Модификаторы `const`

Аналогично `get_next_visible_line_offset_from`, но учитывает индексы переноса строк. В возвращаемом векторе `x` — строка, `y` — индекс переноса.

<a id="entry-ecd08303e2dde4"></a>

### `get_next_visible_line_offset_from(line: int, visible_amount: int) → int`

[text_edit.cpp, строка 4402](../source/scene/323d72e2354159.html#f156)

Модификаторы `const`

Возвращает количество до следующей видимой строки от `line` до `line + visible_amount`. Также можно вести обратный отсчет. Например, если в [TextEdit](type-TextEdit.md) 5 строк, а строки 2 и 3 скрыты, вызов этого с `line = 1, visible_amount = 1` вернет 3.

<a id="entry-cad3ec7c2bc6b3"></a>

### `get_pos_at_line_column(line: int, column: int) → Vector2i`

[text_edit.cpp, строка 5084](../source/scene/323d72e2354159.html#f189)

Модификаторы `const`

Возвращает локальную позицию для заданных `line` и `column`. Если `x` или `y` возвращаемого вектора равны `-1`, позиция находится за пределами видимой области элемента управления.
**Примечание:** Позиция Y соответствует нижней стороне линии. Используйте `get_rect_at_line_column`, чтобы получить позицию верхней стороны.

<a id="entry-da2da59cc79b6e"></a>

### `get_previous_composite_character_column(line: int, column: int) → int`

[text_edit.cpp, строка 6265](../source/scene/323d72e2354159.html#f255)

Модификаторы `const`

Возвращает правильный столбец в начале составного символа, например ❤️‍🩹 (исцеляющее сердце; Unicode: `U+2764 U+FE0F U+200D U+1FA79`), который состоит из более чем одной кодовой точки Unicode, если каретка находится в конце составного символа. Также возвращает правильный столбец с кареткой в середине графемы и для несоставных символов.
**Примечание:** Для проверки местоположения каретки используйте `get_previous_composite_character_column(get_caret_line(), get_caret_column())`

<a id="entry-b26887d4031f98"></a>

### `get_rect_at_line_column(line: int, column: int) → Rect2i`

[text_edit.cpp, строка 5089](../source/scene/323d72e2354159.html#f190)

Модификаторы `const`

Возвращает локальную позицию и размер графемы в заданных `line` и `column`. Если позиция `x` или `y` возвращаемого прямоугольника равна `-1`, позиция находится за пределами видимой области элемента управления.
**Примечание:** Позиция Y возвращаемого прямоугольника соответствует верхней стороне строки, в отличие от `get_pos_at_line_column`, который возвращает нижнюю сторону.

<a id="entry-cb90fcf0f308b9"></a>

### `get_saved_version() → int`

[text_edit.cpp, строка 4898](../source/scene/323d72e2354159.html#f181)

Модификаторы `const`

Возвращает последнюю сохраненную версию с тегом из `tag_saved_version`.

<a id="entry-c7667dcd951db2"></a>

### `get_scroll_pos_for_line(line: int, wrap_index: int = 0) → float`

[text_edit.cpp, строка 6563](../source/scene/323d72e2354159.html#f288)

Модификаторы `const`

Возвращает позицию прокрутки для `wrap_index` из `line`.

<a id="entry-7b8e097a65a85c"></a>

### `get_selected_text(caret_index: int = -1) → String`

[text_edit.cpp, строка 6088](../source/scene/323d72e2354159.html#f246)

Возвращает текст внутри выделения курсора или всех курсоров, если `caret_index` имеет значение по умолчанию `-1`.

<a id="entry-3f6c48fcccdaef"></a>

### `get_selection_at_line_column(line: int, column: int, include_edges: bool = true, only_selections: bool = true) → int`

[text_edit.cpp, строка 6115](../source/scene/323d72e2354159.html#f247)

Модификаторы `const`

Возвращает индекс каретки выделения в заданных `line` и `column` или `-1`, если его нет.
Если `include_edges` равно `false`, позиция должна быть внутри выделения, а не на каком-либо конце. Если `only_selections` равно `false`, каретки без выделения также будут учитываться.

<a id="entry-f352404c4c324f"></a>

### `get_selection_column(caret_index: int = 0) → int`

[text_edit.cpp, строка 9136](../source/scene/323d72e2354159.html#f422)

Модификаторы `const`

Возвращает исходный начальный столбец выборки.

**deprecated** Вместо этого используйте `get_selection_origin_column`.

<a id="entry-d643a53ad2fe0b"></a>

### `get_selection_from_column(caret_index: int = 0) → int`

[text_edit.cpp, строка 6283](../source/scene/323d72e2354159.html#f257)

Модификаторы `const`

Возвращает столбец начала выделения. Возвращает столбец каретки, если выделения нет.

<a id="entry-f8086589b3f058"></a>

### `get_selection_from_line(caret_index: int = 0) → int`

[text_edit.cpp, строка 6275](../source/scene/323d72e2354159.html#f256)

Модификаторы `const`

Возвращает начальную строку выделения. Возвращает строку каретки, если выделения нет.

<a id="entry-21a57a244355e7"></a>

### `get_selection_line(caret_index: int = 0) → int`

[text_edit.cpp, строка 9132](../source/scene/323d72e2354159.html#f421)

Модификаторы `const`

Возвращает исходную начальную строку выделения.

**deprecated** Вместо этого используйте `get_selection_origin_line`.

<a id="entry-099d96021bd10c"></a>

### `get_selection_mode() → int`

[text_edit.cpp, строка 5886](../source/scene/323d72e2354159.html#f239)

Модификаторы `const`

Перечисление результата `TextEdit.SelectionMode`

Возвращает текущий режим выбора.

<a id="entry-e43dfb0f3e10ce"></a>

### `get_selection_origin_column(caret_index: int = 0) → int`

[text_edit.cpp, строка 6250](../source/scene/323d72e2354159.html#f253)

Модификаторы `const`

Возвращает исходный столбец выделения. Это противоположный конец от каретки.

<a id="entry-fa4686fc6c3715"></a>

### `get_selection_origin_line(caret_index: int = 0) → int`

[text_edit.cpp, строка 6245](../source/scene/323d72e2354159.html#f252)

Модификаторы `const`

Возвращает исходную линию выделения. Это противоположный конец от каретки.

<a id="entry-c63e0f2bd31237"></a>

### `get_selection_to_column(caret_index: int = 0) → int`

[text_edit.cpp, строка 6305](../source/scene/323d72e2354159.html#f259)

Модификаторы `const`

Возвращает конечный столбец выделения. Возвращает столбец каретки, если выделения нет.

<a id="entry-88c263b1b64168"></a>

### `get_selection_to_line(caret_index: int = 0) → int`

[text_edit.cpp, строка 6297](../source/scene/323d72e2354159.html#f258)

Модификаторы `const`

Возвращает конечную строку выделения. Возвращает строку каретки, если выделения нет.

<a id="entry-7e9739dc3f30b6"></a>

### `get_sorted_carets(include_ignored_carets: bool = false) → PackedInt32Array`

[text_edit.cpp, строка 5490](../source/scene/323d72e2354159.html#f217)

Модификаторы `const`

Возвращает каретки, отсортированные по выбору, начиная с самой низкой строки и столбца до самого высокого (сверху вниз текста).
Если `include_ignored_carets` равен `false`, каретки из `multicaret_edit_ignore_caret` будут игнорироваться.

<a id="entry-9aed89bb57da5f"></a>

### `get_tab_size() → int`

[text_edit.cpp, строка 3852](../source/scene/323d72e2354159.html#f108)

Модификаторы `const`

Возвращает размер табуляции [TextEdit](type-TextEdit.md).

<a id="entry-df41f3f34021da"></a>

### `get_total_gutter_width() → int`

[text_edit.cpp, строка 6842](../source/scene/323d72e2354159.html#f315)

Модификаторы `const`

Возвращает общую ширину всех промежутков и внутренних отступов.

<a id="entry-9dec9dd9d086d9"></a>

### `get_total_visible_line_count() → int`

[text_edit.cpp, строка 6675](../source/scene/323d72e2354159.html#f297)

Модификаторы `const`

Возвращает общее количество строк в тексте. Включает перенесенные строки и исключает свернутые строки. Если `wrap_mode` установлен в `LINE_WRAPPING_NONE` и ни одна строка не свернута (см. `CodeEdit.is_line_folded`), то это эквивалентно `get_line_count`. См. `get_visible_line_count_in_range` для ограниченного диапазона строк.

<a id="entry-3cd28db7e84358"></a>

### `get_v_scroll_bar() → VScrollBar`

[text_edit.cpp, строка 6496](../source/scene/323d72e2354159.html#f276)

Модификаторы `const`

Возвращает [VScrollBar](type-VScrollBar.md) для [TextEdit](type-TextEdit.md).

<a id="entry-eb2b6be38fe557"></a>

### `get_version() → int`

[text_edit.cpp, строка 4894](../source/scene/323d72e2354159.html#f180)

Модификаторы `const`

Возвращает текущую версию [TextEdit](type-TextEdit.md). Версия представляет собой количество записанных операций в истории отмен/повторов.

<a id="entry-aa228498850c49"></a>

### `get_visible_line_count() → int`

[text_edit.cpp, строка 6647](../source/scene/323d72e2354159.html#f295)

Модификаторы `const`

Возвращает количество визуально умещающихся строк, округленное в меньшую сторону, на основе высоты этого элемента управления.

<a id="entry-d151eb5ad779fe"></a>

### `get_visible_line_count_in_range(from_line: int, to_line: int) → int`

[text_edit.cpp, строка 6651](../source/scene/323d72e2354159.html#f296)

Модификаторы `const`

Возвращает общее количество строк между `from_line` и `to_line` (включительно) в тексте. Это включает перенесенные строки и исключает свернутые строки. Если диапазон охватывает все строки, это эквивалентно `get_total_visible_line_count`.

<a id="entry-c889fb1218b8fb"></a>

### `get_word_at_pos(position: Vector2) → String`

[text_edit.cpp, строка 4998](../source/scene/323d72e2354159.html#f186)

Модификаторы `const`

Возвращает слово (текст) в `position`.

<a id="entry-deb66e77a609c0"></a>

### `get_word_under_caret(caret_index: int = -1) → String`

[text_edit.cpp, строка 5820](../source/scene/323d72e2354159.html#f231)

Модификаторы `const`

Возвращает текст [String](type-String.md) со словом, находящимся под курсором.

<a id="entry-7562753d5c3257"></a>

### `has_ime_text() → bool`

[text_edit.cpp, строка 3699](../source/scene/323d72e2354159.html#f94)

Модификаторы `const`

Возвращает `true`, если у пользователя есть текст в [редакторе метода ввода](https://en.wikipedia.org/wiki/Input_method) (IME).

<a id="entry-87a5f45539c4c3"></a>

### `has_redo() → bool`

[text_edit.cpp, строка 4752](../source/scene/323d72e2354159.html#f174)

Модификаторы `const`

Возвращает `true`, если доступно действие «повторить».

<a id="entry-a61e45b30741a6"></a>

### `has_selection(caret_index: int = -1) → bool`

[text_edit.cpp, строка 6075](../source/scene/323d72e2354159.html#f245)

Модификаторы `const`

Возвращает `true`, если пользователь выбрал текст.

<a id="entry-d28c56fbc210d9"></a>

### `has_undo() → bool`

[text_edit.cpp, строка 4744](../source/scene/323d72e2354159.html#f173)

Модификаторы `const`

Возвращает `true`, если доступно действие «отменить».

<a id="entry-11d17b521eec65"></a>

### `insert_line_at(line: int, text: String) → void`

[text_edit.cpp, строка 4244](../source/scene/323d72e2354159.html#f150)

Вставляет новую строку с `text` в `line`.

<a id="entry-c4696ce4b22cd0"></a>

### `insert_text(text: String, line: int, column: int, before_selection_begin: bool = true, before_selection_end: bool = false) → void`

[text_edit.cpp, строка 4356](../source/scene/323d72e2354159.html#f153)

Вставляет `text` в `line` и `column`.
Если `before_selection_begin` имеет значение `true`, то каретки и выделения, начинающиеся с `line` и `column`, будут перемещены в конец вставленного текста вместе со всеми каретками после него.
Если `before_selection_end` имеет значение `true`, то выделения, заканчивающиеся на `line` и `column`, будут расширены до конца вставленного текста. Эти параметры можно использовать для вставки текста внутри или за пределами выделений.

<a id="entry-ddc587bd7c98c1"></a>

### `insert_text_at_caret(text: String, caret_index: int = -1) → void`

[text_edit.cpp, строка 4321](../source/scene/323d72e2354159.html#f152)

Вставьте указанный текст в позицию курсора.

<a id="entry-302c1685d9c6a3"></a>

### `is_caret_after_selection_origin(caret_index: int = 0) → bool`

[text_edit.cpp, строка 6319](../source/scene/323d72e2354159.html#f260)

Модификаторы `const`

Возвращает `true`, если курсор выделения находится после начала выделения. Это можно использовать для определения направления выделения.

<a id="entry-d5d99993aaa95e"></a>

### `is_caret_visible(caret_index: int = 0) → bool`

[text_edit.cpp, строка 5704](../source/scene/323d72e2354159.html#f224)

Модификаторы `const`

Возвращает `true`, если курсор виден, `false` в противном случае. Курсор будет считаться скрытым, если он находится за пределами прокручиваемой области, когда прокрутка включена.
**Примечание:** `is_caret_visible` не учитывает, что курсор находится вне экрана, если он все еще находится в прокручиваемой области. Он вернет `true`, даже если курсор находится вне экрана, пока он соответствует собственным условиям [TextEdit](type-TextEdit.md) для видимости. Это включает использование `scroll_fit_content_width` и `scroll_fit_content_height`, которые заставляют [TextEdit](type-TextEdit.md) расширяться за пределы области просмотра.
**Примечание:** Этот метод *не* гарантирует точную проверку видимости сразу после установки позиции курсора. Правильное значение может быть доступно только в следующем кадре после завершения отрисовки [TextEdit](type-TextEdit.md). Это также относится к любой операции, которая вызывает изменение размера [TextEdit](type-TextEdit.md).

<a id="entry-41ba088614c4c2"></a>

### `is_dragging_cursor() → bool`

[text_edit.cpp, строка 5183](../source/scene/323d72e2354159.html#f193)

Модификаторы `const`

Возвращает `true`, если пользователь перетаскивает мышь для прокрутки, выбора или перетаскивания текста.

<a id="entry-34f1bdfccf6302"></a>

### `is_gutter_clickable(gutter: int) → bool`

[text_edit.cpp, строка 6871](../source/scene/323d72e2354159.html#f319)

Модификаторы `const`

Возвращает `true`, если разделительная полоса по указанному индексу является кликабельной. См. `set_gutter_clickable`.

<a id="entry-14ef097dd0e37b"></a>

### `is_gutter_drawn(gutter: int) → bool`

[text_edit.cpp, строка 6855](../source/scene/323d72e2354159.html#f317)

Модификаторы `const`

Возвращает `true`, если желоб по указанному индексу в данный момент отрисован. См. `set_gutter_draw`.

<a id="entry-58b8392917e165"></a>

### `is_gutter_overwritable(gutter: int) → bool`

[text_edit.cpp, строка 6881](../source/scene/323d72e2354159.html#f321)

Модификаторы `const`

Возвращает `true`, если желоб по указанному индексу перезаписываемый. См. `set_gutter_overwritable`.

<a id="entry-39474d40d3e627"></a>

### `is_in_mulitcaret_edit() → bool`

[text_edit.cpp, строка 5696](../source/scene/323d72e2354159.html#f222)

Модификаторы `const`

Возвращает `true`, если был вызван `begin_multicaret_edit`, а `end_multicaret_edit` еще не был вызван.

<a id="entry-c363b3433d38e4"></a>

### `is_line_gutter_clickable(line: int, gutter: int) → bool`

[text_edit.cpp, строка 7003](../source/scene/323d72e2354159.html#f333)

Модификаторы `const`

Возвращает `true`, если разделительная полоса в указанном индексе на указанной строке является кликабельной. См. `set_line_gutter_clickable`.

<a id="entry-93f529873e2351"></a>

### `is_line_in_viewport(line: int) → bool`

[text_edit.cpp, строка 6680](../source/scene/323d72e2354159.html#f298)

Модификаторы `const`

Возвращает `true`, если заданная строка находится в пределах прокручиваемой области окна просмотра.

<a id="entry-73182e4b2b30a7"></a>

### `is_line_wrapped(line: int) → bool`

[text_edit.cpp, строка 6412](../source/scene/323d72e2354159.html#f267)

Модификаторы `const`

Возвращает, если заданная строка перенесена.

<a id="entry-26eb7c944cfb92"></a>

### `is_menu_visible() → bool`

[text_edit.cpp, строка 4553](../source/scene/323d72e2354159.html#f166)

Модификаторы `const`

Возвращает `true`, если меню видимо. Используйте это вместо `get_menu().visible` для повышения производительности (чтобы избежать создания меню). См. `get_menu`.

<a id="entry-df823ec5435c97"></a>

### `is_mouse_over_selection(edges: bool, caret_index: int = -1) → bool`

[text_edit.cpp, строка 5187](../source/scene/323d72e2354159.html#f194)

Модификаторы `const`

Возвращает `true`, если мышь находится над выделением. Если `edges` равно `true`, края считаются частью выделения.

<a id="entry-f7e7b2bc0fc3be"></a>

### `is_overtype_mode_enabled() → bool`

[text_edit.cpp, строка 3888](../source/scene/323d72e2354159.html#f114)

Модификаторы `const`

Возвращает `true`, если включен режим замены. См. `set_overtype_mode_enabled`.

<a id="entry-1a6723c637715c"></a>

### `menu_option(option: int) → void`

[text_edit.cpp, строка 4557](../source/scene/323d72e2354159.html#f167)

Выполняет заданное действие, определенное в перечислении `MenuItems`.

<a id="entry-78c4961f28ac5d"></a>

### `merge_gutters(from_line: int, to_line: int) → void`

[text_edit.cpp, строка 6886](../source/scene/323d72e2354159.html#f322)

Объединить желоба из `from_line` в `to_line`. Будут скопированы только перезаписываемые желоба. См. `set_gutter_overwritable`.

<a id="entry-979157b4a9d559"></a>

### `merge_overlapping_carets() → void`

[text_edit.cpp, строка 5574](../source/scene/323d72e2354159.html#f219)

Объединяет все перекрывающиеся каретки. Отдает предпочтение самой новой каретке или каретке с выделением.
Если `is_in_mulitcaret_edit` равно `true`, объединение будет поставлено в очередь на конец редактирования с несколькими каретками. См. `begin_multicaret_edit` и `end_multicaret_edit`.
**Примечание:** Это вызывается не при изменении положения каретки, а после определенных действий, поэтому возможно попасть в состояние, когда каретки перекрываются.

<a id="entry-1ab6b1708fe32c"></a>

### `multicaret_edit_ignore_caret(caret_index: int) → bool`

[text_edit.cpp, строка 5700](../source/scene/323d72e2354159.html#f223)

Модификаторы `const`

Возвращает `true`, если заданный `caret_index` следует игнорировать как часть редактирования с несколькими каретками. См. `begin_multicaret_edit` и `end_multicaret_edit`. Каретки, которые следует игнорировать, — это те, которые были частью удаленного текста и, скорее всего, будут объединены в конце редактирования, или каретки, которые были добавлены во время редактирования.
Рекомендуется `continue` в цикле, итерирующем по нескольким кареткам, если каретка должна игнорироваться.

<a id="entry-6176d7b945923c"></a>

### `paste(caret_index: int = -1) → void`

[text_edit.cpp, строка 4531](../source/scene/323d72e2354159.html#f163)

Вставить в текущее местоположение. Можно переопределить с помощью `_paste`.

<a id="entry-5720699be2d8d2"></a>

### `paste_primary_clipboard(caret_index: int = -1) → void`

[text_edit.cpp, строка 4538](../source/scene/323d72e2354159.html#f164)

Вставляет основной буфер обмена.

<a id="entry-2ddf9f51fac1af"></a>

### `redo() → void`

[text_edit.cpp, строка 4822](../source/scene/323d72e2354159.html#f176)

Выполните операцию Вперёд.

<a id="entry-50b57a7ff27d7a"></a>

### `remove_caret(caret: int) → void`

[text_edit.cpp, строка 5313](../source/scene/323d72e2354159.html#f210)

Удаляет указанный индекс каретки.
**Примечание:** Это может привести к корректировке всех остальных индексов каретки.

<a id="entry-cb599033351f70"></a>

### `remove_gutter(gutter: int) → void`

[text_edit.cpp, строка 6785](../source/scene/323d72e2354159.html#f307)

Удаляет желоб по указанному индексу.

<a id="entry-4a23d98983fe48"></a>

### `remove_line_at(line: int, move_carets_down: bool = true) → void`

[text_edit.cpp, строка 4257](../source/scene/323d72e2354159.html#f151)

Удаляет строку текста в `line`. Каретки на этой строке будут пытаться соответствовать своей предыдущей визуальной позиции x.
Если `move_carets_down` равен `true`, каретки переместятся на следующую строку вниз, в противном случае каретки переместятся вверх.

<a id="entry-ae7d2f9c207bdf"></a>

### `remove_secondary_carets() → void`

[text_edit.cpp, строка 5338](../source/scene/323d72e2354159.html#f212)

Удаляет все дополнительные каретки.

<a id="entry-d2414ccdc665b1"></a>

### `remove_text(from_line: int, from_column: int, to_line: int, to_column: int) → void`

[text_edit.cpp, строка 4370](../source/scene/323d72e2354159.html#f154)

Удаляет текст между указанными позициями.

<a id="entry-55773c596bddd0"></a>

### `search(text: String, flags: int, from_line: int, from_column: int) → Vector2i`

[text_edit.cpp, строка 4911](../source/scene/323d72e2354159.html#f184)

Модификаторы `const`

Выполнить поиск внутри текста. Флаги поиска можно указать в перечислении `SearchFlags`.
В возвращаемом векторе `x` — столбец, `y` — строка. Если результаты не найдены, оба равны `-1`.



```gdscript
var result = search("print", SEARCH_WHOLE_WORDS, 0, 0)
if result.x != -1:
	# Результат найден.
	var line_number = result.y
	var column_number = result.x
```




```csharp
Vector2I result = Search("print", (uint)TextEdit.SearchFlags.WholeWords, 0, 0);
if (result.X != -1)
{
	// Результат найден.
	int lineNumber = result.Y;
	int columnNumber = result.X;
}
```

<a id="entry-cdc0865c148dd9"></a>

### `select(origin_line: int, origin_column: int, caret_line: int, caret_column: int, caret_index: int = 0) → void`

[text_edit.cpp, строка 6047](../source/scene/323d72e2354159.html#f244)

Выбирает текст из `origin_line` и `origin_column` в `caret_line` и `caret_column` для заданного `caret_index`. Это перемещает начало выделения и каретку. Если позиции совпадают, выделение будет отменено.
Если `selecting_enabled` равно `false`, выделение не произойдет.
**Примечание:** При поддержке нескольких кареток проверка на перекрытие не выполняется. См. `merge_overlapping_carets`.

<a id="entry-83efeecc51cf6a"></a>

### `select_all() → void`

[text_edit.cpp, строка 5890](../source/scene/323d72e2354159.html#f240)

Выделить весь текст.
Если `selecting_enabled` равно `false`, выделение не произойдет.

<a id="entry-7e19ce34d5c012"></a>

### `select_word_under_caret(caret_index: int = -1) → void`

[text_edit.cpp, строка 5905](../source/scene/323d72e2354159.html#f241)

Выделяет слово под курсором.

<a id="entry-43f1ee6049268b"></a>

### `set_caret_column(column: int, adjust_viewport: bool = true, caret_index: int = 0) → void`

[text_edit.cpp, строка 5780](../source/scene/323d72e2354159.html#f228)

Перемещает каретку на указанный индекс `column`.
Если `adjust_viewport` равен `true`, область просмотра будет центрирована в позиции каретки после перемещения.
**Примечание:** При поддержке нескольких кареток проверка на перекрытие не выполняется. См. `merge_overlapping_carets`.

<a id="entry-a7646a0d3d8fd3"></a>

### `set_caret_line(line: int, adjust_viewport: bool = true, can_be_hidden: bool = true, wrap_index: int = 0, caret_index: int = 0) → void`

[text_edit.cpp, строка 5714](../source/scene/323d72e2354159.html#f226)

Перемещает курсор на указанный индекс `line`. Столбец курсора будет перемещен в ту же визуальную позицию, в которой он находился при последнем вызове `set_caret_column`, или закреплен в конце строки.
Если `adjust_viewport` имеет значение `true`, область просмотра будет центрирована в позиции курсора после перемещения.
Если `can_be_hidden` имеет значение `true`, указанная `line` может быть скрыта.
Если `wrap_index` имеет значение `-1`, столбец курсора будет закреплен по длине `line`. Если `wrap_index` больше `-1`, столбец будет перемещен, чтобы попытаться сопоставить визуальную позицию x на `wrap_index` строки с позицией с момента последнего вызова `set_caret_column`.
**Примечание:** При поддержке нескольких кареток проверка на перекрытие не производится. См. `merge_overlapping_carets`.

<a id="entry-ae373abd2bd6a6"></a>

### `set_gutter_clickable(gutter: int, clickable: bool) → void`

[text_edit.cpp, строка 6860](../source/scene/323d72e2354159.html#f318)

Если `true`, курсор мыши изменится на указывающую руку (`Control.CURSOR_POINTING_HAND`) при наведении на желоб по указанному индексу. См. `is_gutter_clickable` и `set_line_gutter_clickable`.

<a id="entry-3ae2111064f535"></a>

### `set_gutter_custom_draw(column: int, draw_callback: Callable) → void`

[text_edit.cpp, строка 6919](../source/scene/323d72e2354159.html#f323)

Установите пользовательский обратный вызов отрисовки для желоба по указанному индексу. `draw_callback` должен принимать следующие аргументы: индекс линии [int](type-int.md), индекс желоба [int](type-int.md) и область [Rect2](type-Rect2.md). Этот обратный вызов работает только в том случае, если тип желоба — `GUTTER_TYPE_CUSTOM` (см. `set_gutter_type`).

<a id="entry-4c60dbb0ece5a9"></a>

### `set_gutter_draw(gutter: int, draw: bool) → void`

[text_edit.cpp, строка 6846](../source/scene/323d72e2354159.html#f316)

Если `true`, то рисуется желоб по указанному индексу. Тип желоба (`set_gutter_type`) определяет, как он рисуется. См. `is_gutter_drawn`.

<a id="entry-98a51cda0e74a5"></a>

### `set_gutter_name(gutter: int, name: String) → void`

[text_edit.cpp, строка 6802](../source/scene/323d72e2354159.html#f309)

Устанавливает имя желоба по указанному индексу.

<a id="entry-ea6882a41937f3"></a>

### `set_gutter_overwritable(gutter: int, overwritable: bool) → void`

[text_edit.cpp, строка 6876](../source/scene/323d72e2354159.html#f320)

Если `true`, то данные строки желоба по указанному индексу могут быть переопределены при использовании `merge_gutters`. См. `is_gutter_overwritable`.

<a id="entry-fdd73345bd1d9e"></a>

### `set_gutter_type(gutter: int, type: int) → void`

[text_edit.cpp, строка 6812](../source/scene/323d72e2354159.html#f311)

Аргумент `type` · Перечисление `TextEdit.GutterType`

Устанавливает тип желоба (gutter) по указанному индексу. Жёлоба могут содержать значки, текст или пользовательские визуальные эффекты.

<a id="entry-5c5cfcada24799"></a>

### `set_gutter_width(gutter: int, width: int) → void`

[text_edit.cpp, строка 6828](../source/scene/323d72e2354159.html#f313)

Установите ширину желоба по указанному индексу.

<a id="entry-49c6a80ca2034e"></a>

### `set_line(line: int, new_text: String) → void`

[text_edit.cpp, строка 4075](../source/scene/323d72e2354159.html#f140)

Устанавливает текст для определенной `line`.
Каретки на строке будут пытаться сохранить свою визуальную позицию x.

<a id="entry-9a19df024c4745"></a>

### `set_line_as_center_visible(line: int, wrap_index: int = 0) → void`

[text_edit.cpp, строка 6595](../source/scene/323d72e2354159.html#f291)

Размещает `wrap_index` параметра `line` в центре области просмотра.

<a id="entry-c1090e7d4be9d4"></a>

### `set_line_as_first_visible(line: int, wrap_index: int = 0) → void`

[text_edit.cpp, строка 6581](../source/scene/323d72e2354159.html#f289)

Размещает `wrap_index` параметра `line` в верхней части области просмотра.

<a id="entry-b7f87f55adfc67"></a>

### `set_line_as_last_visible(line: int, wrap_index: int = 0) → void`

[text_edit.cpp, строка 6614](../source/scene/323d72e2354159.html#f292)

Размещает `wrap_index` параметра `line` в нижней части области просмотра.

<a id="entry-25ce514f388e61"></a>

### `set_line_background_color(line: int, color: Color) → void`

[text_edit.cpp, строка 7010](../source/scene/323d72e2354159.html#f334)

Устанавливает пользовательский цвет фона для данной строки. Если прозрачный, этот цвет применяется поверх цвета фона по умолчанию (см. `background_color`). Если установлено значение `Color(0, 0, 0, 0)`, дополнительный цвет не применяется.

<a id="entry-7d972119de3cc1"></a>

### `set_line_gutter_clickable(line: int, gutter: int, clickable: bool) → void`

[text_edit.cpp, строка 6997](../source/scene/323d72e2354159.html#f332)

Если `clickable` равен `true`, делает `gutter` на указанной `line` кликабельным. Это похоже на `set_gutter_clickable`, но для одной строки. Если `is_gutter_clickable` равен `true`, это не даст никакого эффекта. Смотрите `is_line_gutter_clickable` и `gutter_clicked`.

<a id="entry-698b1aecb05303"></a>

### `set_line_gutter_icon(line: int, gutter: int, icon: Texture2D) → void`

[text_edit.cpp, строка 6961](../source/scene/323d72e2354159.html#f328)

Устанавливает значок для `gutter` на `line` на `icon`. Это работает только в том случае, если тип желоба — `GUTTER_TYPE_ICON` (см. `set_gutter_type`).

<a id="entry-2e67649210d682"></a>

### `set_line_gutter_item_color(line: int, gutter: int, color: Color) → void`

[text_edit.cpp, строка 6979](../source/scene/323d72e2354159.html#f330)

Устанавливает цвет для `gutter` в `line` на `color`.

<a id="entry-48abfb1daa8719"></a>

### `set_line_gutter_metadata(line: int, gutter: int, metadata: Variant) → void`

[text_edit.cpp, строка 6931](../source/scene/323d72e2354159.html#f324)

Устанавливает метаданные для `gutter` в `line` на `metadata`.

<a id="entry-3abfb1d9d8fc34"></a>

### `set_line_gutter_text(line: int, gutter: int, text: String) → void`

[text_edit.cpp, строка 6943](../source/scene/323d72e2354159.html#f326)

Устанавливает текст для `gutter` на `line` на `text`. Это работает только в том случае, если типом gutter является `GUTTER_TYPE_STRING` (см. `set_gutter_type`).

<a id="entry-db726d9bd679d5"></a>

### `set_overtype_mode_enabled(enabled: bool) → void`

[text_edit.cpp, строка 3879](../source/scene/323d72e2354159.html#f113)

Если `true`, включает режим замены. В этом режиме ввод текста переопределяет существующий текст вместо вставки текста. Действие `ProjectSettings.input/ui_text_toggle_insert_mode` переключает режим замены. См. `is_overtype_mode_enabled`.

<a id="entry-957c0c04467ad5"></a>

### `set_search_flags(flags: int) → void`

[text_edit.cpp, строка 4907](../source/scene/323d72e2354159.html#f183)

Устанавливает `flags` поиска. Используется с `set_search_text` для выделения вхождений искомого текста. Флаги поиска можно указать из перечисления `SearchFlags`.

<a id="entry-cf750d4f090ab9"></a>

### `set_search_text(search_text: String) → void`

[text_edit.cpp, строка 4903](../source/scene/323d72e2354159.html#f182)

Устанавливает текст поиска. См. `set_search_flags`.

<a id="entry-9a01efd5677707"></a>

### `set_selection_mode(mode: int) → void`

[text_edit.cpp, строка 5882](../source/scene/323d72e2354159.html#f238)

Аргумент `mode` · Перечисление `TextEdit.SelectionMode`

Устанавливает текущий режим выбора.

<a id="entry-80096f0bf44018"></a>

### `set_selection_origin_column(column: int, caret_index: int = 0) → void`

[text_edit.cpp, строка 6216](../source/scene/323d72e2354159.html#f251)

Устанавливает исходный столбец выбора в `column` для заданного `caret_index`. Если исходный столбец выбора перемещается в позицию каретки, выбор будет отменен.

<a id="entry-1a951d39738078"></a>

### `set_selection_origin_line(line: int, can_be_hidden: bool = true, wrap_index: int = -1, caret_index: int = 0) → void`

[text_edit.cpp, строка 6163](../source/scene/323d72e2354159.html#f250)

Устанавливает исходную линию выделения на `line` для заданного `caret_index`. Если исходная линия выделения перемещается в позицию каретки, выделение будет отменено.
Если `can_be_hidden` равно `false`, строка будет установлена на ближайшую нескрытую строку ниже или выше.
Если `wrap_index` равно `-1`, столбец исходной линии выделения будет ограничен длиной `line`. Если `wrap_index` больше `-1`, столбец будет перемещен, чтобы попытаться сопоставить визуальную позицию x на `wrap_index` строки с позицией с момента последнего вызова `set_selection_origin_column` или `select`.

<a id="entry-86717c46b6d221"></a>

### `set_tab_size(size: int) → void`

[text_edit.cpp, строка 3840](../source/scene/323d72e2354159.html#f107)

Устанавливает размер табуляции для [TextEdit](type-TextEdit.md).

<a id="entry-db9fa3cd30aded"></a>

### `set_tooltip_request_func(callback: Callable) → void`

[text_edit.cpp, строка 3692](../source/scene/323d72e2354159.html#f93)

Предоставьте пользовательский текст подсказки. Метод обратного вызова должен принимать следующие аргументы: `hovered_word: String`.

<a id="entry-8c5c5f8fa8aa4b"></a>

### `skip_selection_for_next_occurrence() → void`

[text_edit.cpp, строка 5996](../source/scene/323d72e2354159.html#f243)

Перемещает выделение и курсор на следующее вхождение текущего выделения. Если активного выделения нет, перемещает на следующее вхождение слова под курсором.

<a id="entry-11de794816048e"></a>

### `start_action(action: int) → void`

[text_edit.cpp, строка 4684](../source/scene/323d72e2354159.html#f168)

Аргумент `action` · Перечисление `TextEdit.EditAction`

Начинает действие, завершит текущее действие, если `action` отличается.
Действие также завершится после вызова `end_action`, после срабатывания `ProjectSettings.gui/timers/text_edit_idle_detect_sec` или нового отменяемого шага за пределами вызовов `start_action` и `end_action`.

<a id="entry-f81592895fb4f1"></a>

### `swap_lines(from_line: int, to_line: int) → void`

[text_edit.cpp, строка 4204](../source/scene/323d72e2354159.html#f149)

Меняет местами две строки. Каретки будут поменяны местами со строками.

<a id="entry-8792d7a5850000"></a>

### `tag_saved_version() → void`

[text_edit.cpp, строка 4890](../source/scene/323d72e2354159.html#f179)

Отметьте текущую версию как сохраненную.

<a id="entry-25f6739f5bc236"></a>

### `undo() → void`

[text_edit.cpp, строка 4756](../source/scene/323d72e2354159.html#f175)

Выполните операцию Назад.

## Свойства

<a id="entry-0cf5b539fb4199"></a>

### `autowrap_mode`

Тип `int` · Запись `set_autowrap_mode` · Чтение `get_autowrap_mode` · Перечисление `TextServer.AutowrapMode` · По умолчанию `3`

Если `wrap_mode` установлен в `LINE_WRAPPING_BOUNDARY`, задает режим переноса текста.

<a id="entry-110302a624eb98"></a>

### `backspace_deletes_composite_character_enabled`

Тип `bool` · Запись `set_backspace_deletes_composite_character_enabled` · Чтение `is_backspace_deletes_composite_character_enabled` · По умолчанию `false`

Если `true` и `caret_mid_grapheme` в значении `false`, Возврат удаляет весь составной символ, такой как ❤️‍🩹, вместо удаления части составного символа.

<a id="entry-cb9121446d7720"></a>

### `caret_blink`

Тип `bool` · Запись `set_caret_blink_enabled` · Чтение `is_caret_blink_enabled` · По умолчанию `false`

Если `true`, курсор мигает.

<a id="entry-2585359156ea1b"></a>

### `caret_blink_interval`

Тип `float` · Запись `set_caret_blink_interval` · Чтение `get_caret_blink_interval` · По умолчанию `0.65`

Интервал мигания курсора (в секундах).

<a id="entry-d17cf76d0d3528"></a>

### `caret_draw_when_editable_disabled`

Тип `bool` · Запись `set_draw_caret_when_editable_disabled` · Чтение `is_drawing_caret_when_editable_disabled` · По умолчанию `false`

Если `true`, курсор будет виден, когда `editable` отключен.

<a id="entry-96cb3ad80941a0"></a>

### `caret_mid_grapheme`

Тип `bool` · Запись `set_caret_mid_grapheme_enabled` · Чтение `is_caret_mid_grapheme_enabled` · По умолчанию `false`

Разрешить перемещение курсора, выбор и удаление отдельных компонентов составного символа.
**Примечание:** `Backspace` всегда удаляет отдельные компоненты составного символа.

<a id="entry-4c04818efd7299"></a>

### `caret_move_on_right_click`

Тип `bool` · Запись `set_move_caret_on_right_click_enabled` · Чтение `is_move_caret_on_right_click_enabled` · По умолчанию `true`

Если `true`, щелчок правой кнопкой мыши перемещает курсор в позицию мыши перед отображением контекстного меню.
Если `false`, контекстное меню игнорирует местоположение мыши.

<a id="entry-2574a26d5c6754"></a>

### `caret_multiple`

Тип `bool` · Запись `set_multiple_carets_enabled` · Чтение `is_multiple_carets_enabled` · По умолчанию `true`

Если `true`, разрешено несколько кареток. Щелчок левой кнопкой мыши с `Alt` добавляет новую каретку. См. `add_caret` и `get_caret_count`.

<a id="entry-1c22a363ffbffa"></a>

### `caret_type`

Тип `int` · Запись `set_caret_type` · Чтение `get_caret_type` · Перечисление `TextEdit.CaretType` · По умолчанию `0`

Установите тип курсора для рисования.

<a id="entry-6bba396e881881"></a>

### `context_menu_enabled`

Тип `bool` · Запись `set_context_menu_enabled` · Чтение `is_context_menu_enabled` · По умолчанию `true`

Если `true`, щелчок правой кнопкой мыши отображает контекстное меню.

<a id="entry-c4fedeb3f45e6b"></a>

### `custom_word_separators`

Тип `String` · Запись `set_custom_word_separators` · Чтение `get_custom_word_separators` · По умолчанию `""`

Символы, которые следует рассматривать как разделители слов, если `use_custom_word_separators` имеет значение `true`. Символы следует определять без разделителей, например `#_!`.

<a id="entry-13ca6f023788be"></a>

### `deselect_on_focus_loss_enabled`

Тип `bool` · Запись `set_deselect_on_focus_loss_enabled` · Чтение `is_deselect_on_focus_loss_enabled` · По умолчанию `true`

Если `true`, выделенный текст будет снят с выделения при потере фокуса.

<a id="entry-bee04abf1d645c"></a>

### `drag_and_drop_selection_enabled`

Тип `bool` · Запись `set_drag_and_drop_selection_enabled` · Чтение `is_drag_and_drop_selection_enabled` · По умолчанию `true`

Если `true`, разрешить перетаскивание выделенного текста. Текст по-прежнему можно перетаскивать из других источников.

<a id="entry-fbb78a164c894c"></a>

### `draw_control_chars`

Тип `bool` · Запись `set_draw_control_chars` · Чтение `get_draw_control_chars` · По умолчанию `false`

Если `true`, отображаются управляющие символы.

<a id="entry-836ea1be6121ab"></a>

### `draw_spaces`

Тип `bool` · Запись `set_draw_spaces` · Чтение `is_drawing_spaces` · По умолчанию `false`

Если `true`, символ «пробел» будет иметь видимое представление.

<a id="entry-2711c939b13d4e"></a>

### `draw_tabs`

Тип `bool` · Запись `set_draw_tabs` · Чтение `is_drawing_tabs` · По умолчанию `false`

Если `true`, символ «табуляции» будет иметь видимое представление.

<a id="entry-76511f7980edcb"></a>

### `editable`

Тип `bool` · Запись `set_editable` · Чтение `is_editable` · По умолчанию `true` · keywords `readonly, disabled, enabled`

Если `false`, существующий текст не может быть изменен и новый текст не может быть добавлен.

<a id="entry-eaf6ce99047c95"></a>

### `emoji_menu_enabled`

Тип `bool` · Запись `set_emoji_menu_enabled` · Чтение `is_emoji_menu_enabled` · По умолчанию `true`

Если `true`, меню «Эмодзи и символы» включено.

<a id="entry-cca3d68774efc5"></a>

### `empty_selection_clipboard_enabled`

Тип `bool` · Запись `set_empty_selection_clipboard_enabled` · Чтение `is_empty_selection_clipboard_enabled` · По умолчанию `true`

Если `true`, копирование или вырезание без выделения выполняется на всех строках с кареткой. В противном случае копирование и вырезание требуют выделения.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для TextEdit.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-19d17c88ec7e6f"></a>

### `highlight_all_occurrences`

Тип `bool` · Запись `set_highlight_all_occurrences` · Чтение `is_highlight_all_occurrences_enabled` · По умолчанию `false`

Если `true`, все вхождения выбранного текста будут выделены.

<a id="entry-4be443b2decfaa"></a>

### `highlight_current_line`

Тип `bool` · Запись `set_highlight_current_line` · Чтение `is_highlight_current_line_enabled` · По умолчанию `false`

Если `true`, то строка, содержащая курсор, будет выделена.

<a id="entry-08bb5e8c7feffd"></a>

### `indent_wrapped_lines`

Тип `bool` · Запись `set_indent_wrapped_lines` · Чтение `is_indent_wrapped_lines` · По умолчанию `false`

Если `true`, все перенесенные строки имеют такой же отступ, как и развернутая строка.

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-2bbe48f79a6aa2"></a>

### `middle_mouse_paste_enabled`

Тип `bool` · Запись `set_middle_mouse_paste_enabled` · Чтение `is_middle_mouse_paste_enabled` · По умолчанию `true`

Если `false`, использование средней кнопки мыши для вставки буфера обмена будет отключено.
**Примечание:** Этот метод реализован только в Linux.

<a id="entry-43ba1b31cfdeff"></a>

### `minimap_draw`

Тип `bool` · Запись `set_draw_minimap` · Чтение `is_drawing_minimap` · По умолчанию `false`

Если `true`, отображается мини-карта, предоставляющая схему исходного кода. Мини-карта использует фиксированный размер текста.

<a id="entry-45b954d7f16b2e"></a>

### `minimap_width`

Тип `int` · Запись `set_minimap_width` · Чтение `get_minimap_width` · По умолчанию `80`

Ширина мини-карты в пикселях.

<a id="entry-930044eb81a4b0"></a>

### `mouse_default_cursor_shape`

Тип `int` · Запись `set_default_cursor_shape` · Чтение `get_default_cursor_shape` · Переопределяет `Control` · Перечисление `Control.CursorShape` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для TextEdit.

Форма курсора по умолчанию для этого элемента управления. Полезно для плагинов Godot и приложений или игр, которые используют системные курсоры мыши.
**Примечание:** В Linux формы могут различаться в зависимости от темы курсора системы.

<a id="entry-85fca03b98a9c7"></a>

### `placeholder_text`

Тип `String` · Запись `set_placeholder` · Чтение `get_placeholder` · По умолчанию `""`

Текст, отображаемый, когда [TextEdit](type-TextEdit.md) пуст. Это **не** значение по умолчанию для [TextEdit](type-TextEdit.md) (см. `text`).

<a id="entry-b681247586277a"></a>

### `scroll_fit_content_height`

Тип `bool` · Запись `set_fit_content_height_enabled` · Чтение `is_fit_content_height_enabled` · По умолчанию `false`

Если `true`, [TextEdit](type-TextEdit.md) подгоняет свою минимальную высоту под количество видимых строк вместо вертикальной прокрутки. Если установлена максимальная высота (например, через `Control.custom_maximum_size`) и содержимое превышает её, отображается вертикальная полоса прокрутки.

<a id="entry-0be1ab120b1e5f"></a>

### `scroll_fit_content_width`

Тип `bool` · Запись `set_fit_content_width_enabled` · Чтение `is_fit_content_width_enabled` · По умолчанию `false`

Если `true`, [TextEdit](type-TextEdit.md) подгоняет свою минимальную ширину под самую широкую строку вместо горизонтальной прокрутки. Если установлена максимальная ширина (например, через `Control.custom_maximum_size`) и содержимое превышает её, отображается горизонтальная полоса прокрутки.

<a id="entry-2179c9565efa81"></a>

### `scroll_horizontal`

Тип `int` · Запись `set_h_scroll` · Чтение `get_h_scroll` · По умолчанию `0`

Если есть горизонтальная полоса прокрутки, это определяет текущее значение горизонтальной прокрутки в пикселях.

<a id="entry-fe44e0c758e885"></a>

### `scroll_past_end_of_file`

Тип `bool` · Запись `set_scroll_past_end_of_file_enabled` · Чтение `is_scroll_past_end_of_file_enabled` · По умолчанию `false`

Разрешить прокрутку за пределы последней строки в «виртуальное» пространство.

<a id="entry-f6102215ea72ad"></a>

### `scroll_smooth`

Тип `bool` · Запись `set_smooth_scroll_enabled` · Чтение `is_smooth_scroll_enabled` · По умолчанию `false`

Прокручивайте текст плавно, не переходя к следующему месту.

<a id="entry-c5060825f8530f"></a>

### `scroll_v_scroll_speed`

Тип `float` · Запись `set_v_scroll_speed` · Чтение `get_v_scroll_speed` · По умолчанию `80.0`

Устанавливает скорость прокрутки с помощью мини-карты или когда включен `scroll_smooth`.

<a id="entry-f0c1e4461ed361"></a>

### `scroll_vertical`

Тип `float` · Запись `set_v_scroll` · Чтение `get_v_scroll` · По умолчанию `0.0`

Если имеется вертикальная полоса прокрутки, это определяет текущее значение вертикальной прокрутки в номерах строк, начиная с 0 для верхней строки.

<a id="entry-717407fc3a70e8"></a>

### `selecting_enabled`

Тип `bool` · Запись `set_selecting_enabled` · Чтение `is_selecting_enabled` · По умолчанию `true`

Если `true`, текст может быть выбран.
Если `false`, текст не может быть выбран пользователем или методами `select` или `select_all`.

<a id="entry-8a34837f8d392c"></a>

### `shortcut_keys_enabled`

Тип `bool` · Запись `set_shortcut_keys_enabled` · Чтение `is_shortcut_keys_enabled` · По умолчанию `true`

Если `true`, сочетания клавиш для пунктов контекстного меню включены, даже если контекстное меню отключено.

<a id="entry-7e0bd36a6849d9"></a>

### `structured_text_bidi_override`

Тип `int` · Запись `set_structured_text_bidi_override` · Чтение `get_structured_text_bidi_override` · Перечисление `TextServer.StructuredTextParser` · По умолчанию `0`

Установите переопределение алгоритма BiDi для структурированного текста.

<a id="entry-01c76e8b24592c"></a>

### `structured_text_bidi_override_options`

Тип `Array` · Запись `set_structured_text_bidi_override_options` · Чтение `get_structured_text_bidi_override_options` · По умолчанию `[]`

Установите дополнительные параметры для переопределения BiDi.

<a id="entry-10ec4786210123"></a>

### `syntax_highlighter`

Тип `SyntaxHighlighter` · Запись `set_syntax_highlighter` · Чтение `get_syntax_highlighter`

Подсветка синтаксиса для использования.
**Примечание:** Экземпляр [SyntaxHighlighter](type-SyntaxHighlighter.md) не следует использовать в нескольких узлах [TextEdit](type-TextEdit.md).

<a id="entry-0c2a859815133b"></a>

### `tab_input_mode`

Тип `bool` · Запись `set_tab_input_mode` · Чтение `get_tab_input_mode` · По умолчанию `true`

Если `true`, `ProjectSettings.input/ui_text_indent` вводит символ `Tab`, в противном случае фокус клавиатуры перемещается на следующий [Control](type-Control.md) в сцене.

<a id="entry-567ed06344a635"></a>

### `text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Строковое значение [TextEdit](type-TextEdit.md).

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания базового текста.

<a id="entry-f9ec2f3d3585a7"></a>

### `use_custom_word_separators`

Тип `bool` · Запись `set_use_custom_word_separators` · Чтение `is_custom_word_separators_enabled` · По умолчанию `false`

Если `false`, при использовании `Ctrl + Left` или `Ctrl + Right` (`Cmd + Left` или `Cmd + Right` на macOS) привязки будут использовать поведение `use_default_word_separators`. Если `true`, он также остановит курсор, если будет обнаружен символ внутри `custom_word_separators`. Полезно для перемещения подслов. Это поведение также будет применено к поведению выделения текста.

<a id="entry-af17ff3929b1c9"></a>

### `use_default_word_separators`

Тип `bool` · Запись `set_use_default_word_separators` · Чтение `is_default_word_separators_enabled` · По умолчанию `true`

Если `false`, привязка `Ctrl + Left` или `Ctrl + Right` (`Cmd + Left` или `Cmd + Right` на macOS) остановит перемещение курсора только в случае обнаружения пробела или знака препинания. Если `true`, то курсор также остановится, если символ является частью `!"#$%&'()*+,-./:;<=>?@[\]^`{|}~`, таблицы общей пунктуации Unicode или таблицы пунктуации Unicode CJK. Полезно для перемещения подслов. Это поведение также будет применено к поведению выделения текста.

<a id="entry-b66dd1587cab29"></a>

### `virtual_keyboard_enabled`

Тип `bool` · Запись `set_virtual_keyboard_enabled` · Чтение `is_virtual_keyboard_enabled` · По умолчанию `true`

Если `true`, встроенная виртуальная клавиатура включена на платформах, которые ее поддерживают.

<a id="entry-d9a5fcc4217368"></a>

### `virtual_keyboard_show_on_focus`

Тип `bool` · Запись `set_virtual_keyboard_show_on_focus` · Чтение `get_virtual_keyboard_show_on_focus` · По умолчанию `true`

Если `true`, то собственная виртуальная клавиатура отображается при фокусировке на платформах, которые ее поддерживают.

<a id="entry-09ec5c3f985938"></a>

### `wrap_mode`

Тип `int` · Запись `set_line_wrapping_mode` · Чтение `get_line_wrapping_mode` · Перечисление `TextEdit.LineWrappingMode` · По умолчанию `0`

Устанавливает используемый режим переноса строк.

## Элементы темы

<a id="entry-53222c4338e3bd"></a>

### `background_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Устанавливает фоновый цвет [Color](type-Color.md) этого [TextEdit](type-TextEdit.md).

**deprecated** Вместо этого назначьте [StyleBoxFlat](type-StyleBoxFlat.md) элементу `normal` и установите для элемента `StyleBoxFlat.bg_color` желаемый цвет фона.

<a id="entry-e72152b524ebbc"></a>

### `caret_background_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) текста за кареткой при использовании блочной каретки.

<a id="entry-19a24fe729977c"></a>

### `caret_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) каретки. Можно установить полностью прозрачный цвет, чтобы полностью скрыть каретку.

<a id="entry-38b49c72ce6f1e"></a>

### `current_line_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.25, 0.25, 0.26, 0.8)`

Фон [Color](type-Color.md) строки, содержащей курсор.

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Устанавливает шрифт [Color](type-Color.md).

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста [TextEdit](type-TextEdit.md).

<a id="entry-1e963ea2129595"></a>

### `font_placeholder_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.6)`

Цвет шрифта для `placeholder_text`.

<a id="entry-75f734608132a9"></a>

### `font_readonly_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

Устанавливает шрифт [Color](type-Color.md), когда `editable` отключен.

<a id="entry-b53d2ecfe190c8"></a>

### `font_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 0)`

Устанавливает [Color](type-Color.md) выделенного текста. Если равно `Color(0, 0, 0, 0)`, то будет проигнорирован.

<a id="entry-6cff7209727fdb"></a>

### `search_result_border_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.3, 0.3, 0.3, 0.4)`

[Color](type-Color.md) границы вокруг текста, соответствующего поисковому запросу.

<a id="entry-e392bdbf996822"></a>

### `search_result_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.3, 0.3, 0.3, 1)`

[Color](type-Color.md) позади текста, соответствующего поисковому запросу.

<a id="entry-929a88446ff67d"></a>

### `selection_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.5, 0.5, 0.5, 1)`

Устанавливает цвет подсветки [Color](type-Color.md) выделенного текста.

<a id="entry-6b6b7f952fe8a1"></a>

### `word_highlighted_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.5, 0.5, 0.5, 0.25)`

Устанавливает выделение [Color](type-Color.md) нескольких вхождений. `highlight_all_occurrences` должен быть включен.

<a id="entry-f480867d5f3647"></a>

### `caret_width`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Ширина каретки в пикселях. Большие значения можно использовать для улучшения доступности, обеспечивая легкую видимость каретки или для обеспечения согласованности с большим размером шрифта. Если установлено значение `0` или ниже, ширина каретки автоматически устанавливается на 1 пиксель и умножается на коэффициент масштабирования дисплея.

<a id="entry-c6bf9397faa944"></a>

### `line_spacing`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Дополнительный вертикальный интервал между строками (в пикселях), интервал добавляется к спуску строки. Это значение может быть отрицательным.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-a9a5dfb4f9a229"></a>

### `wrap_offset`

Категория темы `constant` · Тип `int` · По умолчанию `10`

Задает дополнительный отступ для ширины переноса строки.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

Устанавливает [Font](type-Font.md) по умолчанию.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Устанавливает размер шрифта по умолчанию.

<a id="entry-185bef88ef683d"></a>

### `space`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для символов пробельного текста.

<a id="entry-c5d19736e3216e"></a>

### `tab`

Категория темы `icon` · Тип `Texture2D`

Устанавливает пользовательскую [Texture2D](type-Texture2D.md) для символов текста табуляции.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Устанавливает [StyleBox](type-StyleBox.md), когда находится в фокусе. [Theme_item focus] [StyleBox](type-StyleBox.md) отображается *над* базовым [StyleBox](type-StyleBox.md), поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-d8f4515963973b"></a>

### `normal`

Категория темы `style` · Тип `StyleBox`

Устанавливает [StyleBox](type-StyleBox.md) этого [TextEdit](type-TextEdit.md).

<a id="entry-f1d8214d67b979"></a>

### `read_only`

Категория темы `style` · Тип `StyleBox` · keywords `enabled, disabled, editable`

Устанавливает [StyleBox](type-StyleBox.md) этого [TextEdit](type-TextEdit.md), когда `editable` отключен.

## Сигналы

<a id="entry-c6888139eb105c"></a>

### `caret_changed()`

Вызывается при изменении положения курсора.

<a id="entry-34e1edaf41f6c9"></a>

### `gutter_added()`

Выделяется при добавлении желоба.

<a id="entry-78603ae3c9530b"></a>

### `gutter_clicked(line: int, gutter: int)`

Издается при нажатии на желоб.

<a id="entry-ceee37eee8b057"></a>

### `gutter_removed()`

Выделяется при снятии желоба.

<a id="entry-8e5c1d41645b33"></a>

### `lines_edited_from(from_line: int, to_line: int)`

Выдается немедленно при изменении текста.
При добавлении текста `from_line` будет меньше, чем `to_line`. При удалении `to_line` будет меньше, чем `from_line`.

<a id="entry-96ad9600929d71"></a>

### `text_changed()`

Выдается при изменении текста.

<a id="entry-8693570c08de1e"></a>

### `text_set()`

Вызывается при вызове `clear` или при установке `text`.

## Константы и перечисления

<a id="entry-77df69993668ef"></a>

### `MENU_CUT`

Значение `0` · Перечисление `MenuItems`

Вырезает (копирует и очищает) выделенный текст.

<a id="entry-bb4a7d53cd11ed"></a>

### `MENU_COPY`

Значение `1` · Перечисление `MenuItems`

Копирует выделенный текст.

<a id="entry-b4098089456825"></a>

### `MENU_PASTE`

Значение `2` · Перечисление `MenuItems`

Вставляет текст из буфера обмена поверх выделенного текста (или в позицию курсора).

<a id="entry-f8ec6b469d4f87"></a>

### `MENU_CLEAR`

Значение `3` · Перечисление `MenuItems`

Удаляет весь текст [TextEdit](type-TextEdit.md).

<a id="entry-bc75bd789e2de6"></a>

### `MENU_SELECT_ALL`

Значение `4` · Перечисление `MenuItems`

Выделяет весь текст [TextEdit](type-TextEdit.md).

<a id="entry-95c914720cb2f1"></a>

### `MENU_UNDO`

Значение `5` · Перечисление `MenuItems`

Отменяет предыдущее действие.

<a id="entry-3c309e81a73d45"></a>

### `MENU_REDO`

Значение `6` · Перечисление `MenuItems`

Повторяет предыдущее действие.

<a id="entry-de95e799796e27"></a>

### `MENU_SUBMENU_TEXT_DIR`

Значение `7` · Перечисление `MenuItems`

Идентификатор подменю «Направление написания текста».

<a id="entry-c3f06b6793eadd"></a>

### `MENU_DIR_INHERITED`

Значение `8` · Перечисление `MenuItems`

Устанавливает унаследованное направление текста.

<a id="entry-57428d60d1f086"></a>

### `MENU_DIR_AUTO`

Значение `9` · Перечисление `MenuItems`

Устанавливает автоматическое направление текста.

<a id="entry-ce831e64e7f97b"></a>

### `MENU_DIR_LTR`

Значение `10` · Перечисление `MenuItems`

Устанавливает направление текста слева направо.

<a id="entry-c5fbb2807e4d10"></a>

### `MENU_DIR_RTL`

Значение `11` · Перечисление `MenuItems`

Устанавливает направление текста справа налево.

<a id="entry-a39c226c966b1d"></a>

### `MENU_DISPLAY_UCC`

Значение `12` · Перечисление `MenuItems`

Переключает отображение управляющего символа.

<a id="entry-f87b4abbb340d9"></a>

### `MENU_SUBMENU_INSERT_UCC`

Значение `13` · Перечисление `MenuItems`

Идентификатор подменю «Вставить управляющий символ».

<a id="entry-bcaaeb9b950496"></a>

### `MENU_INSERT_LRM`

Значение `14` · Перечисление `MenuItems`

Вставляет символ знака слева направо (LRM).

<a id="entry-fdeae62d0ddcd7"></a>

### `MENU_INSERT_RLM`

Значение `15` · Перечисление `MenuItems`

Вставляет символ с письмом справа налево (RLM).

<a id="entry-8a521db940362b"></a>

### `MENU_INSERT_LRE`

Значение `16` · Перечисление `MenuItems`

Вставляет начало символа вставки слева направо (LRE).

<a id="entry-e794e743e72224"></a>

### `MENU_INSERT_RLE`

Значение `17` · Перечисление `MenuItems`

Вставляет начало символа вставки справа налево (RLE).

<a id="entry-e0601524a3c4a5"></a>

### `MENU_INSERT_LRO`

Значение `18` · Перечисление `MenuItems`

Вставляет начало символа переопределения слева направо (LRO).

<a id="entry-fee9f9b17762c9"></a>

### `MENU_INSERT_RLO`

Значение `19` · Перечисление `MenuItems`

Вставляет начало символа переопределения справа налево (RLO).

<a id="entry-7c312cdf65f630"></a>

### `MENU_INSERT_PDF`

Значение `20` · Перечисление `MenuItems`

Вставляет символ форматирования направления поп-арта (PDF).

<a id="entry-c42871254b3f1b"></a>

### `MENU_INSERT_ALM`

Значение `21` · Перечисление `MenuItems`

Вставляет символ арабской буквы (ALM).

<a id="entry-d10f0516e2ddf9"></a>

### `MENU_INSERT_LRI`

Значение `22` · Перечисление `MenuItems`

Вставляет изолирующий символ слева направо (LRI).

<a id="entry-7e6f3f53196cdc"></a>

### `MENU_INSERT_RLI`

Значение `23` · Перечисление `MenuItems`

Вставляет изолирующий символ справа налево (RLI).

<a id="entry-a9ed8ef5aa6c63"></a>

### `MENU_INSERT_FSI`

Значение `24` · Перечисление `MenuItems`

Вставляет первый сильный изолятный (FSI) символ.

<a id="entry-7cf8dca820a179"></a>

### `MENU_INSERT_PDI`

Значение `25` · Перечисление `MenuItems`

Вставляет символ изоляции направления поп-музыки (PDI).

<a id="entry-ec04ce415eefa3"></a>

### `MENU_INSERT_ZWJ`

Значение `26` · Перечисление `MenuItems`

Вставляет символ объединения нулевой ширины (ZWJ).

<a id="entry-055b0890837ceb"></a>

### `MENU_INSERT_ZWNJ`

Значение `27` · Перечисление `MenuItems`

Вставляет символ нулевой ширины, не являющийся объединяющим (ZWNJ).

<a id="entry-e0579ff90f1346"></a>

### `MENU_INSERT_WJ`

Значение `28` · Перечисление `MenuItems`

Вставляет символ объединения слов (WJ).

<a id="entry-649b0329aac3d4"></a>

### `MENU_INSERT_SHY`

Значение `29` · Перечисление `MenuItems`

Вставляет символ мягкого дефиса (SHY).

<a id="entry-2a16e47fd76812"></a>

### `MENU_EMOJI_AND_SYMBOL`

Значение `30` · Перечисление `MenuItems`

Открывает системный выбор эмодзи и символов.

<a id="entry-5a126869ef67fa"></a>

### `MENU_MAX`

Значение `31` · Перечисление `MenuItems`

Представляет размер перечисления `MenuItems`.

<a id="entry-a1a2af76a1de40"></a>

### `ACTION_NONE`

Значение `0` · Перечисление `EditAction`

Текущих действий нет.

<a id="entry-0de12a69610dd7"></a>

### `ACTION_TYPING`

Значение `1` · Перечисление `EditAction`

Действие ввода текста.

<a id="entry-31a835ee0daf37"></a>

### `ACTION_BACKSPACE`

Значение `2` · Перечисление `EditAction`

Обратное действие удаления.

<a id="entry-d1a7fefeda0e7e"></a>

### `ACTION_DELETE`

Значение `3` · Перечисление `EditAction`

Действие прямого удаления.

<a id="entry-34a54738368d60"></a>

### `SEARCH_MATCH_CASE`

Значение `1` · Перечисление `SearchFlags`

При поиске учитывайте регистр.

<a id="entry-99d15a53c436f7"></a>

### `SEARCH_WHOLE_WORDS`

Значение `2` · Перечисление `SearchFlags`

При поиске сопоставляйте целые слова.

<a id="entry-48921ecd5bb88b"></a>

### `SEARCH_BACKWARDS`

Значение `4` · Перечисление `SearchFlags`

Поиск от конца к началу.

<a id="entry-1fc96447313f5a"></a>

### `CARET_TYPE_LINE`

Значение `0` · Перечисление `CaretType`

Вертикальная линия каретки.

<a id="entry-690a0cafc0e201"></a>

### `CARET_TYPE_BLOCK`

Значение `1` · Перечисление `CaretType`

Блокировка курсора (каретки).

<a id="entry-55958e38c33389"></a>

### `SELECTION_MODE_NONE`

Значение `0` · Перечисление `SelectionMode`

Не выбирать.

<a id="entry-e7c7117551f77e"></a>

### `SELECTION_MODE_SHIFT`

Значение `1` · Перечисление `SelectionMode`

Выбрать так, как будто нажата клавиша `shift`.

<a id="entry-252cbbe94aadb7"></a>

### `SELECTION_MODE_POINTER`

Значение `2` · Перечисление `SelectionMode`

Выбирайте отдельные символы, как если бы пользователь щелкнул один раз.

<a id="entry-6316092db4c4eb"></a>

### `SELECTION_MODE_WORD`

Значение `3` · Перечисление `SelectionMode`

Выделяйте целые слова, как если бы пользователь дважды щелкнул по ним.

<a id="entry-da343a5900c6fe"></a>

### `SELECTION_MODE_LINE`

Значение `4` · Перечисление `SelectionMode`

Выделять целые строки, как если бы пользователь щелкнул три раза.

<a id="entry-1f02efedf8592c"></a>

### `LINE_WRAPPING_NONE`

Значение `0` · Перечисление `LineWrappingMode`

Перенос строк отключен.

<a id="entry-216bf67a9ad84a"></a>

### `LINE_WRAPPING_BOUNDARY`

Значение `1` · Перечисление `LineWrappingMode`

Перенос строк происходит на границе элемента управления, за пределами того, что обычно видно.

<a id="entry-3c307e3d1a3a40"></a>

### `GUTTER_TYPE_STRING`

Значение `0` · Перечисление `GutterType`

Если для поля ввода задано значение строки с помощью метода `set_gutter_type`, оно используется для размещения текста, заданного с помощью метода `set_line_gutter_text`.

<a id="entry-3539eb10c082b6"></a>

### `GUTTER_TYPE_ICON`

Значение `1` · Перечисление `GutterType`

Если желоб установлен в качестве значка с помощью метода `set_gutter_type`, он используется для размещения значка, установленного с помощью метода `set_line_gutter_icon`.

<a id="entry-5518dfa254cf16"></a>

### `GUTTER_TYPE_CUSTOM`

Значение `2` · Перечисление `GutterType`

Если желоб настроен как пользовательский с помощью `set_gutter_type`, он используется для хранения пользовательских визуальных элементов, управляемых методом обратного вызова, установленным с помощью метода `set_gutter_custom_draw`.

## Дополнительные методы в дампе Windows

<a id="entry-fc2a41effaaeaa"></a>

### `set_editable(enabled: bool) → void`

[text_edit.cpp, строка 3735](../source/scene/323d72e2354159.html#f97)

Записывает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70a0e85d728611"></a>

### `is_editable() → bool`

[text_edit.cpp, строка 3749](../source/scene/323d72e2354159.html#f98)

Возвращает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[text_edit.cpp, строка 3753](../source/scene/323d72e2354159.html#f99)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[text_edit.cpp, строка 3782](../source/scene/323d72e2354159.html#f100)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[text_edit.cpp, строка 3786](../source/scene/323d72e2354159.html#f101)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[text_edit.cpp, строка 3804](../source/scene/323d72e2354159.html#f102)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[text_edit.cpp, строка 3808](../source/scene/323d72e2354159.html#f103)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[text_edit.cpp, строка 3819](../source/scene/323d72e2354159.html#f104)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[text_edit.cpp, строка 3823](../source/scene/323d72e2354159.html#f105)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[text_edit.cpp, строка 3836](../source/scene/323d72e2354159.html#f106)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0ae0d599ff858"></a>

### `set_indent_wrapped_lines(enabled: bool) → void`

[text_edit.cpp, строка 3856](../source/scene/323d72e2354159.html#f109)

Записывает значение свойства `indent_wrapped_lines`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-35cfb090dc5000"></a>

### `is_indent_wrapped_lines() → bool`

[text_edit.cpp, строка 3866](../source/scene/323d72e2354159.html#f110)

Возвращает значение свойства `indent_wrapped_lines`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2fc789cb639324"></a>

### `set_tab_input_mode(enabled: bool) → void`

[text_edit.cpp, строка 3870](../source/scene/323d72e2354159.html#f111)

Записывает значение свойства `tab_input_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-337e5dc35e9319"></a>

### `get_tab_input_mode() → bool`

[text_edit.cpp, строка 3874](../source/scene/323d72e2354159.html#f112)

Возвращает значение свойства `tab_input_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-196802e1544ed1"></a>

### `set_context_menu_enabled(enabled: bool) → void`

[text_edit.cpp, строка 3892](../source/scene/323d72e2354159.html#f115)

Записывает значение свойства `context_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ace803c5ad263f"></a>

### `is_context_menu_enabled() → bool`

[text_edit.cpp, строка 3896](../source/scene/323d72e2354159.html#f116)

Возвращает значение свойства `context_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fb1fdec2e529c6"></a>

### `set_emoji_menu_enabled(enable: bool) → void`

[text_edit.cpp, строка 3905](../source/scene/323d72e2354159.html#f118)

Записывает значение свойства `emoji_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c3e39bf36c5f8"></a>

### `is_emoji_menu_enabled() → bool`

[text_edit.cpp, строка 3911](../source/scene/323d72e2354159.html#f119)

Возвращает значение свойства `emoji_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-19e54589b08019"></a>

### `set_backspace_deletes_composite_character_enabled(enable: bool) → void`

[text_edit.cpp, строка 3915](../source/scene/323d72e2354159.html#f120)

Записывает значение свойства `backspace_deletes_composite_character_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a92edc128cf025"></a>

### `is_backspace_deletes_composite_character_enabled() → bool`

[text_edit.cpp, строка 3919](../source/scene/323d72e2354159.html#f121)

Возвращает значение свойства `backspace_deletes_composite_character_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e65742bb343bcb"></a>

### `set_shortcut_keys_enabled(enabled: bool) → void`

[text_edit.cpp, строка 3923](../source/scene/323d72e2354159.html#f122)

Записывает значение свойства `shortcut_keys_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92e85eb4d5161b"></a>

### `is_shortcut_keys_enabled() → bool`

[text_edit.cpp, строка 3927](../source/scene/323d72e2354159.html#f123)

Возвращает значение свойства `shortcut_keys_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ef33cd03c1c465"></a>

### `set_virtual_keyboard_enabled(enabled: bool) → void`

[text_edit.cpp, строка 3931](../source/scene/323d72e2354159.html#f124)

Записывает значение свойства `virtual_keyboard_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-064eb0d005f6ab"></a>

### `is_virtual_keyboard_enabled() → bool`

[text_edit.cpp, строка 3935](../source/scene/323d72e2354159.html#f125)

Возвращает значение свойства `virtual_keyboard_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5634dd5133dba"></a>

### `set_virtual_keyboard_show_on_focus(show_on_focus: bool) → void`

[text_edit.cpp, строка 3939](../source/scene/323d72e2354159.html#f126)

Записывает значение свойства `virtual_keyboard_show_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ef569730933ae"></a>

### `get_virtual_keyboard_show_on_focus() → bool`

[text_edit.cpp, строка 3943](../source/scene/323d72e2354159.html#f127)

Возвращает значение свойства `virtual_keyboard_show_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-65c95a3e932395"></a>

### `set_middle_mouse_paste_enabled(enabled: bool) → void`

[text_edit.cpp, строка 3947](../source/scene/323d72e2354159.html#f128)

Записывает значение свойства `middle_mouse_paste_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03d42a777b0d3c"></a>

### `is_middle_mouse_paste_enabled() → bool`

[text_edit.cpp, строка 3951](../source/scene/323d72e2354159.html#f129)

Возвращает значение свойства `middle_mouse_paste_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b72b252e6b1a8c"></a>

### `set_empty_selection_clipboard_enabled(enabled: bool) → void`

[text_edit.cpp, строка 3955](../source/scene/323d72e2354159.html#f130)

Записывает значение свойства `empty_selection_clipboard_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5f25d2b260081d"></a>

### `is_empty_selection_clipboard_enabled() → bool`

[text_edit.cpp, строка 3959](../source/scene/323d72e2354159.html#f131)

Возвращает значение свойства `empty_selection_clipboard_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[text_edit.cpp, строка 4039](../source/scene/323d72e2354159.html#f135)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[text_edit.cpp, строка 4043](../source/scene/323d72e2354159.html#f136)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80b122142688d7"></a>

### `set_placeholder(text: String) → void`

[text_edit.cpp, строка 4059](../source/scene/323d72e2354159.html#f138)

Записывает значение свойства `placeholder_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d0847ba517c34"></a>

### `get_placeholder() → String`

[text_edit.cpp, строка 4071](../source/scene/323d72e2354159.html#f139)

Возвращает значение свойства `placeholder_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d4c262aed58c30"></a>

### `set_caret_type(type: enum::TextEdit.CaretType) → void`

[text_edit.cpp, строка 5199](../source/scene/323d72e2354159.html#f195)

Записывает значение свойства `caret_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0ba3205b58ae47"></a>

### `get_caret_type() → enum::TextEdit.CaretType`

[text_edit.cpp, строка 5208](../source/scene/323d72e2354159.html#f196)

Возвращает значение свойства `caret_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-73f2f0b377f062"></a>

### `set_caret_blink_enabled(enable: bool) → void`

[text_edit.cpp, строка 5212](../source/scene/323d72e2354159.html#f197)

Записывает значение свойства `caret_blink`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9058c8c0d48db"></a>

### `is_caret_blink_enabled() → bool`

[text_edit.cpp, строка 5229](../source/scene/323d72e2354159.html#f198)

Возвращает значение свойства `caret_blink`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9a458ec7339ea"></a>

### `set_caret_blink_interval(interval: float) → void`

[text_edit.cpp, строка 5237](../source/scene/323d72e2354159.html#f200)

Записывает значение свойства `caret_blink_interval`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d26cc75332dbf"></a>

### `get_caret_blink_interval() → float`

[text_edit.cpp, строка 5233](../source/scene/323d72e2354159.html#f199)

Возвращает значение свойства `caret_blink_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7ab72470549afc"></a>

### `set_draw_caret_when_editable_disabled(enable: bool) → void`

[text_edit.cpp, строка 5242](../source/scene/323d72e2354159.html#f201)

Записывает значение свойства `caret_draw_when_editable_disabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-235acf32ceb27a"></a>

### `is_drawing_caret_when_editable_disabled() → bool`

[text_edit.cpp, строка 5250](../source/scene/323d72e2354159.html#f202)

Возвращает значение свойства `caret_draw_when_editable_disabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9861033f927e86"></a>

### `set_move_caret_on_right_click_enabled(enable: bool) → void`

[text_edit.cpp, строка 5254](../source/scene/323d72e2354159.html#f203)

Записывает значение свойства `caret_move_on_right_click`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e1b21bc9da6122"></a>

### `is_move_caret_on_right_click_enabled() → bool`

[text_edit.cpp, строка 5258](../source/scene/323d72e2354159.html#f204)

Возвращает значение свойства `caret_move_on_right_click`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a4d419f6052a1f"></a>

### `set_caret_mid_grapheme_enabled(enabled: bool) → void`

[text_edit.cpp, строка 5262](../source/scene/323d72e2354159.html#f205)

Записывает значение свойства `caret_mid_grapheme`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfc64d3541f708"></a>

### `is_caret_mid_grapheme_enabled() → bool`

[text_edit.cpp, строка 5266](../source/scene/323d72e2354159.html#f206)

Возвращает значение свойства `caret_mid_grapheme`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6a4f2d223ede7e"></a>

### `set_multiple_carets_enabled(enabled: bool) → void`

[text_edit.cpp, строка 5270](../source/scene/323d72e2354159.html#f207)

Записывает значение свойства `caret_multiple`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5b11fe783bd904"></a>

### `is_multiple_carets_enabled() → bool`

[text_edit.cpp, строка 5280](../source/scene/323d72e2354159.html#f208)

Возвращает значение свойства `caret_multiple`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-12d4c2b54eb9e0"></a>

### `set_use_default_word_separators(enabled: bool) → void`

[text_edit.cpp, строка 7075](../source/scene/323d72e2354159.html#f342)

Записывает значение свойства `use_default_word_separators`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d78ea266a43d47"></a>

### `is_default_word_separators_enabled() → bool`

[text_edit.cpp, строка 7079](../source/scene/323d72e2354159.html#f343)

Возвращает значение свойства `use_default_word_separators`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bcb84f295e98bb"></a>

### `set_use_custom_word_separators(enabled: bool) → void`

[text_edit.cpp, строка 7105](../source/scene/323d72e2354159.html#f348)

Записывает значение свойства `use_custom_word_separators`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-48a903576e9f19"></a>

### `is_custom_word_separators_enabled() → bool`

[text_edit.cpp, строка 7096](../source/scene/323d72e2354159.html#f346)

Возвращает значение свойства `use_custom_word_separators`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-804a74c72fc759"></a>

### `set_custom_word_separators(custom_word_separators: String) → void`

[text_edit.cpp, строка 7084](../source/scene/323d72e2354159.html#f344)

Записывает значение свойства `custom_word_separators`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5a76e0d9b45c5d"></a>

### `get_custom_word_separators() → String`

[text_edit.cpp, строка 7100](../source/scene/323d72e2354159.html#f347)

Возвращает значение свойства `custom_word_separators`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c09bcc7278ec7"></a>

### `set_selecting_enabled(enable: bool) → void`

[text_edit.cpp, строка 5843](../source/scene/323d72e2354159.html#f232)

Записывает значение свойства `selecting_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fedab7d0343aa8"></a>

### `is_selecting_enabled() → bool`

[text_edit.cpp, строка 5855](../source/scene/323d72e2354159.html#f233)

Возвращает значение свойства `selecting_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b2584e21940c8a"></a>

### `set_deselect_on_focus_loss_enabled(enable: bool) → void`

[text_edit.cpp, строка 5859](../source/scene/323d72e2354159.html#f234)

Записывает значение свойства `deselect_on_focus_loss_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2121d39fc1a119"></a>

### `is_deselect_on_focus_loss_enabled() → bool`

[text_edit.cpp, строка 5870](../source/scene/323d72e2354159.html#f235)

Возвращает значение свойства `deselect_on_focus_loss_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4049525e251999"></a>

### `set_drag_and_drop_selection_enabled(enable: bool) → void`

[text_edit.cpp, строка 5874](../source/scene/323d72e2354159.html#f236)

Записывает значение свойства `drag_and_drop_selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a98a2fda5be5bf"></a>

### `is_drag_and_drop_selection_enabled() → bool`

[text_edit.cpp, строка 5878](../source/scene/323d72e2354159.html#f237)

Возвращает значение свойства `drag_and_drop_selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2ca1184138148d"></a>

### `set_line_wrapping_mode(mode: enum::TextEdit.LineWrappingMode) → void`

[text_edit.cpp, строка 6382](../source/scene/323d72e2354159.html#f263)

Записывает значение свойства `wrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-61d091b3617a9f"></a>

### `get_line_wrapping_mode() → enum::TextEdit.LineWrappingMode`

[text_edit.cpp, строка 6391](../source/scene/323d72e2354159.html#f264)

Возвращает значение свойства `wrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2438df6398ed0c"></a>

### `set_autowrap_mode(autowrap_mode: enum::TextServer.AutowrapMode) → void`

[text_edit.cpp, строка 6395](../source/scene/323d72e2354159.html#f265)

Записывает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-077be92a7e589c"></a>

### `get_autowrap_mode() → enum::TextServer.AutowrapMode`

[text_edit.cpp, строка 6408](../source/scene/323d72e2354159.html#f266)

Возвращает значение свойства `autowrap_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6907efc8c082de"></a>

### `set_smooth_scroll_enabled(enable: bool) → void`

[text_edit.cpp, строка 6470](../source/scene/323d72e2354159.html#f271)

Записывает значение свойства `scroll_smooth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2c968256cd512"></a>

### `is_smooth_scroll_enabled() → bool`

[text_edit.cpp, строка 6475](../source/scene/323d72e2354159.html#f272)

Возвращает значение свойства `scroll_smooth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0dcbe0ba5c9243"></a>

### `set_v_scroll(value: float) → void`

[text_edit.cpp, строка 6504](../source/scene/323d72e2354159.html#f278)

Записывает значение свойства `scroll_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5a4d2497b221fc"></a>

### `get_v_scroll() → float`

[text_edit.cpp, строка 6513](../source/scene/323d72e2354159.html#f279)

Возвращает значение свойства `scroll_vertical`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d25f13d5c81128"></a>

### `set_h_scroll(value: int) → void`

[text_edit.cpp, строка 6517](../source/scene/323d72e2354159.html#f280)

Записывает значение свойства `scroll_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2cefcdddbd0697"></a>

### `get_h_scroll() → int`

[text_edit.cpp, строка 6525](../source/scene/323d72e2354159.html#f281)

Возвращает значение свойства `scroll_horizontal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1008de18fc25ed"></a>

### `set_scroll_past_end_of_file_enabled(enable: bool) → void`

[text_edit.cpp, строка 6479](../source/scene/323d72e2354159.html#f273)

Записывает значение свойства `scroll_past_end_of_file`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-535bec38acd76e"></a>

### `is_scroll_past_end_of_file_enabled() → bool`

[text_edit.cpp, строка 6488](../source/scene/323d72e2354159.html#f274)

Возвращает значение свойства `scroll_past_end_of_file`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d754caa1320340"></a>

### `set_v_scroll_speed(speed: float) → void`

[text_edit.cpp, строка 6529](../source/scene/323d72e2354159.html#f282)

Записывает значение свойства `scroll_v_scroll_speed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e16474d8bdb8ed"></a>

### `get_v_scroll_speed() → float`

[text_edit.cpp, строка 6535](../source/scene/323d72e2354159.html#f283)

Возвращает значение свойства `scroll_v_scroll_speed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4a411252c094a5"></a>

### `set_fit_content_height_enabled(enabled: bool) → void`

[text_edit.cpp, строка 6539](../source/scene/323d72e2354159.html#f284)

Записывает значение свойства `scroll_fit_content_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a4b065d06e1e59"></a>

### `is_fit_content_height_enabled() → bool`

[text_edit.cpp, строка 6547](../source/scene/323d72e2354159.html#f285)

Возвращает значение свойства `scroll_fit_content_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bf09f01d9d99ad"></a>

### `set_fit_content_width_enabled(enabled: bool) → void`

[text_edit.cpp, строка 6551](../source/scene/323d72e2354159.html#f286)

Записывает значение свойства `scroll_fit_content_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8172b75b50ea2"></a>

### `is_fit_content_width_enabled() → bool`

[text_edit.cpp, строка 6559](../source/scene/323d72e2354159.html#f287)

Возвращает значение свойства `scroll_fit_content_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7d86487569c24b"></a>

### `set_draw_minimap(enabled: bool) → void`

[text_edit.cpp, строка 6737](../source/scene/323d72e2354159.html#f301)

Записывает значение свойства `minimap_draw`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-11f2e22b7fd5a4"></a>

### `is_drawing_minimap() → bool`

[text_edit.cpp, строка 6747](../source/scene/323d72e2354159.html#f302)

Возвращает значение свойства `minimap_draw`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-624b41ba9e937c"></a>

### `set_minimap_width(width: int) → void`

[text_edit.cpp, строка 6751](../source/scene/323d72e2354159.html#f303)

Записывает значение свойства `minimap_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c51240a4b08d60"></a>

### `get_minimap_width() → int`

[text_edit.cpp, строка 6761](../source/scene/323d72e2354159.html#f304)

Возвращает значение свойства `minimap_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dced91418dcc9f"></a>

### `set_syntax_highlighter(syntax_highlighter: SyntaxHighlighter) → void`

[text_edit.cpp, строка 7027](../source/scene/323d72e2354159.html#f336)

Записывает значение свойства `syntax_highlighter`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4f8a07efe12dbb"></a>

### `get_syntax_highlighter() → SyntaxHighlighter`

[text_edit.cpp, строка 7044](../source/scene/323d72e2354159.html#f337)

Возвращает значение свойства `syntax_highlighter`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e8baf68d1eb9dc"></a>

### `set_highlight_current_line(enabled: bool) → void`

[text_edit.cpp, строка 7049](../source/scene/323d72e2354159.html#f338)

Записывает значение свойства `highlight_current_line`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-05b28c5541f100"></a>

### `is_highlight_current_line_enabled() → bool`

[text_edit.cpp, строка 7058](../source/scene/323d72e2354159.html#f339)

Возвращает значение свойства `highlight_current_line`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7c02bc39de84c7"></a>

### `set_highlight_all_occurrences(enabled: bool) → void`

[text_edit.cpp, строка 7062](../source/scene/323d72e2354159.html#f340)

Записывает значение свойства `highlight_all_occurrences`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b2d41a92cca419"></a>

### `is_highlight_all_occurrences_enabled() → bool`

[text_edit.cpp, строка 7071](../source/scene/323d72e2354159.html#f341)

Возвращает значение свойства `highlight_all_occurrences`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-70b9d3f4bb6399"></a>

### `get_draw_control_chars() → bool`

[text_edit.cpp, строка 7127](../source/scene/323d72e2354159.html#f351)

Возвращает значение свойства `draw_control_chars`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78fbe96c5e11d3"></a>

### `set_draw_control_chars(enabled: bool) → void`

[text_edit.cpp, строка 7113](../source/scene/323d72e2354159.html#f350)

Записывает значение свойства `draw_control_chars`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-110432e63960e3"></a>

### `set_draw_tabs(enabled: bool) → void`

[text_edit.cpp, строка 7131](../source/scene/323d72e2354159.html#f352)

Записывает значение свойства `draw_tabs`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc079a5c14fa97"></a>

### `is_drawing_tabs() → bool`

[text_edit.cpp, строка 7140](../source/scene/323d72e2354159.html#f353)

Возвращает значение свойства `draw_tabs`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9ea0e01e6741ec"></a>

### `set_draw_spaces(enabled: bool) → void`

[text_edit.cpp, строка 7144](../source/scene/323d72e2354159.html#f354)

Записывает значение свойства `draw_spaces`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f6548d09c60cf1"></a>

### `is_drawing_spaces() → bool`

[text_edit.cpp, строка 7153](../source/scene/323d72e2354159.html#f355)

Возвращает значение свойства `draw_spaces`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/text_edit.compat.inc](../source/scene/20e9b1aa511fd3.html)
- [scene/gui/text_edit.cpp](../source/scene/323d72e2354159.html)
- [scene/gui/text_edit.h](../source/scene/37a8341c9ff175.html)
