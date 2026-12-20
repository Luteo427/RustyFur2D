# LineEdit

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LineEdit.xml)

Поле ввода для однострочного текста.

[LineEdit](type-LineEdit.md) предоставляет поле ввода для редактирования одной строки текста.
- Когда элемент управления [LineEdit](type-LineEdit.md) сфокусирован с помощью клавиш со стрелками на клавиатуре, он только получит фокус, но не перейдет в режим редактирования.
- Чтобы войти в режим редактирования, щелкните элемент управления мышью, см. также `keep_editing_on_text_submit`.
- Чтобы выйти из режима редактирования, нажмите `ui_text_submit` или `ui_cancel` (по умолчанию `Escape`) действия.
- Проверьте `edit`, `unedit`, `is_editing` и `editing_toggled` для получения дополнительной информации.
При вводе текста можно вставлять специальные символы с помощью альтернативных кодов Unicode, OEM или Windows:
- Чтобы ввести кодовые точки Unicode, удерживайте `Alt` и введите кодовую точку на цифровой клавиатуре. Например, чтобы ввести символ `á` (U+00E1), удерживайте `Alt` и введите `+E1` на цифровой клавиатуре (начальные нули можно опустить).
- Чтобы ввести кодовые точки OEM, удерживайте `Alt` и введите код на цифровой клавиатуре. Например, чтобы ввести символ `á` (OEM 160), удерживайте `Alt` и введите `160` на цифровой клавиатуре.
- Чтобы ввести кодовые точки Windows, удерживайте `Alt` и введите код на цифровой клавиатуре. Например, чтобы ввести символ `á` (Windows 0225), удерживайте `Alt` и введите `0`, `2`, `2`, `5` на цифровой клавиатуре. Начальный ноль здесь **не** должен быть опущен, так как именно так кодовые точки Windows отличаются от кодовых точек OEM.
**Важно:**
- Фокусировка [LineEdit](type-LineEdit.md) с помощью `ui_focus_next` (по умолчанию `Tab`) или `ui_focus_prev` (по умолчанию `Shift + Tab`) или `Control.grab_focus` по-прежнему переходит в режим редактирования (для совместимости).
[LineEdit](type-LineEdit.md) содержит множество встроенных сочетаний клавиш, которые всегда доступны (`Ctrl` здесь соответствует `Cmd` на macOS):
- `Ctrl + C`: Копировать
- `Ctrl + X`: Вырезать
- `Ctrl + V` или `Ctrl + Y`: Вставить/"сбросить"
- `Ctrl + Z`: Отменить
- `Ctrl + ~`: Поменять направление ввода.
- `Ctrl + Shift + Z`: Повторить
- `Ctrl + U`: Удалить текст от позиции каретки до начала строки
- `Ctrl + K`: Удалить текст от позиции каретки до конца строки
- `Ctrl + A`: Выделить весь текст
- `Up Arrow`/`Down Arrow`: Переместить каретку в начало/конец строки
В macOS доступны некоторые дополнительные сочетания клавиш:
- `Cmd + F`: То же, что и `Стрелка вправо`, переместить каретку на один символ вправо
- `Cmd + B`: То же, что и `Стрелка влево`, переместить курсор на один символ влево
- `Cmd + P`: То же, что `Стрелка вверх`, переместить курсор на предыдущую строку
- `Cmd + N`: То же, что `Стрелка вниз`, переместить курсор на следующую строку
- `Cmd + D`: То же, что `Delete`, удалить символ справа от курсора
- `Cmd + H`: То же, что `Backspace`, удалить символ слева от курсора
- `Cmd + A`: То же, что `Home`, переместить курсор в начало строки
- `Cmd + E`: То же, что `End`, переместить курсор в конец строки
- `Cmd + Left Arrow`: То же, что `Home`, переместить курсор в начало строки
- `Cmd + Right Arrow`: То же, что `End`, переместить курсор в конец строки
**Примечание:** Перечисленные выше сочетания клавиш для перемещения курсора не зависят от `shortcut_keys_enabled`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-9f58f106873f2d"></a>

### `apply_ime() → void`

[line_edit.cpp, строка 166](../source/scene/f0268e004e8d54.html#f10)

Применяет текст из [редактора метода ввода](https://en.wikipedia.org/wiki/Input_method) (IME) и закрывает IME, если он открыт.

<a id="entry-34739eb4adac4c"></a>

### `cancel_ime() → void`

[line_edit.cpp, строка 153](../source/scene/f0268e004e8d54.html#f9)

Закрывает [Редактор метода ввода](https://en.wikipedia.org/wiki/Input_method) (IME), если он открыт. Любой текст в IME будет потерян.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[line_edit.cpp, строка 2241](../source/scene/f0268e004e8d54.html#f72)

Удаляет `text` [LineEdit](type-LineEdit.md)-s.

<a id="entry-416be19e0bac81"></a>

### `delete_char_at_caret() → void`

Удаляет один символ в текущей позиции курсора (эквивалентно нажатию `Delete`).

<a id="entry-75f5a04eaf59ed"></a>

### `delete_text(from_column: int, to_column: int) → void`

[line_edit.cpp, строка 2109](../source/scene/f0268e004e8d54.html#f58)

Удаляет часть `text`, начиная с позиции `from_column` до `to_column`. Оба параметра должны быть в пределах длины текста.

<a id="entry-c6d0a516abe771"></a>

### `deselect() → void`

[line_edit.cpp, строка 2494](../source/scene/f0268e004e8d54.html#f86)

Очищает текущий выбор.

<a id="entry-faa8ddc430663d"></a>

### `edit(hide_focus: bool = false) → void`

[line_edit.cpp, строка 56](../source/scene/f0268e004e8d54.html#f0)

Позволяет переходить в режим редактирования независимо от того, находится ли элемент [LineEdit](type-LineEdit.md) в фокусе или нет. Если `hide_focus` равно `true`, состояние фокуса не будет отображаться (см. `Control.grab_focus`).
См. также `keep_editing_on_text_submit`.

<a id="entry-0ae61e3a25ca1b"></a>

### `get_menu() → PopupMenu`

[line_edit.cpp, строка 2875](../source/scene/f0268e004e8d54.html#f113)

Модификаторы `const`

Возвращает [PopupMenu](type-PopupMenu.md) этого [LineEdit](type-LineEdit.md). По умолчанию это меню отображается при щелчке правой кнопкой мыши по [LineEdit](type-LineEdit.md).
Вы можете добавлять пользовательские пункты меню или удалять стандартные. Убедитесь, что ваши идентификаторы не конфликтуют со стандартными (см. `MenuItems`). Например:



```gdscript
func _ready():
	var menu = get_menu()
	# Удалить все элементы после «Повторить».
	menu.item_count = menu.get_item_index(MENU_REDO) + 1
	# Добавьте пользовательские элементы.
	menu.add_separator()
	menu.add_item("Insert Date", MENU_MAX + 1)
	# Подключить обратный вызов.
	menu.id_pressed.connect(_on_item_pressed)

func _on_item_pressed(id):
	if id == MENU_MAX + 1:
		insert_text_at_caret(Time.get_date_string_from_system())
```




```csharp
public override void _Ready()
{
	var menu = GetMenu();
	// Удалить все элементы после «Повторить».
	menu.ItemCount = menu.GetItemIndex(LineEdit.MenuItems.Redo) + 1;
	// Добавьте пользовательские элементы.
	menu.AddSeparator();
	menu.AddItem("Insert Date", LineEdit.MenuItems.Max + 1);
	// Добавить обработчик событий.
	menu.IdPressed += OnItemPressed;
}

public void OnItemPressed(int id)
{
	if (id == LineEdit.MenuItems.Max + 1)
	{
		InsertTextAtCaret(Time.GetDateStringFromSystem());
	}
}
```



**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любого из его дочерних элементов, используйте их свойство `Window.visible`.

<a id="entry-5f086b9ae2d844"></a>

### `get_next_composite_character_column(column: int) → int`

[line_edit.cpp, строка 2394](../source/scene/f0268e004e8d54.html#f79)

Модификаторы `const`

Возвращает правильный столбец в конце составного символа, такого как ❤️‍🩹 (исправление сердца; Unicode: `U+2764 U+FE0F U+200D U+1FA79`), который состоит из более чем одной точки кода Unicode, если каретка в начале составного символа. Также возвращает правильный столбец с помощью каретки в средней графеме и для некомпозитных символов.
** Примечание: ** Чтобы проверить в использовании местоположения каретки `get_next_composite_character_column(get_caret_column())`

<a id="entry-c880a998ebd6b6"></a>

### `get_previous_composite_character_column(column: int) → int`

[line_edit.cpp, строка 2403](../source/scene/f0268e004e8d54.html#f80)

Модификаторы `const`

Возвращает правильный столбец в начале композитного символа, такого как ❤️‍🩹 (исправление сердца; Unicode: `U+2764 U+FE0F U+200D U+1FA79`), который состоит из более чем одной точки кода Unicode, если каретка находится в конце составного символа. Также возвращает правильный столбец с помощью каретки в средней графеме и для некомпозитных символов.
** Примечание: ** Чтобы проверить в использовании местоположения каретки `get_previous_composite_character_column(get_caret_column())`

<a id="entry-fd4fe75408cc33"></a>

### `get_scroll_offset() → float`

[line_edit.cpp, строка 2419](../source/scene/f0268e004e8d54.html#f82)

Модификаторы `const`

Возвращает смещение прокрутки из-за `caret_column` в виде количества символов.

<a id="entry-873863b29cf1ec"></a>

### `get_selected_text() → String`

[line_edit.cpp, строка 2509](../source/scene/f0268e004e8d54.html#f88)

Возвращает текст внутри выделения.

<a id="entry-7e4a843c07c8df"></a>

### `get_selection_from_column() → int`

[line_edit.cpp, строка 2517](../source/scene/f0268e004e8d54.html#f89)

Модификаторы `const`

Возвращает начальный столбец выбора.

<a id="entry-f9dce8599b7916"></a>

### `get_selection_to_column() → int`

[line_edit.cpp, строка 2522](../source/scene/f0268e004e8d54.html#f90)

Модификаторы `const`

Возвращает конечный столбец выбора.

<a id="entry-7562753d5c3257"></a>

### `has_ime_text() → bool`

[line_edit.cpp, строка 149](../source/scene/f0268e004e8d54.html#f8)

Модификаторы `const`

Возвращает `true`, если у пользователя есть текст в [редакторе метода ввода](https://en.wikipedia.org/wiki/Input_method) (IME).

<a id="entry-87a5f45539c4c3"></a>

### `has_redo() → bool`

[line_edit.cpp, строка 1792](../source/scene/f0268e004e8d54.html#f39)

Модификаторы `const`

Возвращает `true`, если доступно действие «повторить».

<a id="entry-1a78a9a92ab70b"></a>

### `has_selection() → bool`

[line_edit.cpp, строка 2505](../source/scene/f0268e004e8d54.html#f87)

Модификаторы `const`

Возвращает `true`, если пользователь выбрал текст.

<a id="entry-d28c56fbc210d9"></a>

### `has_undo() → bool`

[line_edit.cpp, строка 1785](../source/scene/f0268e004e8d54.html#f38)

Модификаторы `const`

Возвращает `true`, если доступно действие «отменить».

<a id="entry-6d8d68508c07dc"></a>

### `insert_text_at_caret(text: String) → void`

[line_edit.cpp, строка 2423](../source/scene/f0268e004e8d54.html#f83)

Вставляет `text` в каретку. Если полученное значение длиннее, чем `max_length`, ничего не происходит.

<a id="entry-d08d5c7d4c6873"></a>

### `is_editing() → bool`

[line_edit.cpp, строка 112](../source/scene/f0268e004e8d54.html#f3)

Модификаторы `const`

Возвращает, редактируется ли [LineEdit](type-LineEdit.md).

<a id="entry-26eb7c944cfb92"></a>

### `is_menu_visible() → bool`

[line_edit.cpp, строка 2871](../source/scene/f0268e004e8d54.html#f112)

Модификаторы `const`

Возвращает, видимо ли меню. Используйте это вместо `get_menu().visible` для повышения производительности (чтобы избежать создания меню).

<a id="entry-1a6723c637715c"></a>

### `menu_option(option: int) → void`

[line_edit.cpp, строка 2680](../source/scene/f0268e004e8d54.html#f104)

Выполняет заданное действие, определенное в перечислении `MenuItems`.

<a id="entry-e5fdf2c82d7d0d"></a>

### `select(from: int = 0, to: int = -1) → void`

[line_edit.cpp, строка 2642](../source/scene/f0268e004e8d54.html#f102)

Выбирает символы внутри [LineEdit](type-LineEdit.md) между `from` и `to`. По умолчанию `from` находится в начале, а `to` — в конце.



```gdscript
text = "Welcome"
select() # Выберите "Welcome".
select(4) # Выберите "ome".
select(2, 5) # Выберите "lco".
```




```csharp
Text = "Welcome";
Select(); // Выберите "Welcome".
Select(4); // Выберите "ome".
Select(2, 5); // Выберите "lco".
```

<a id="entry-83efeecc51cf6a"></a>

### `select_all() → void`

[line_edit.cpp, строка 2563](../source/scene/f0268e004e8d54.html#f95)

Выделяет всю [String](type-String.md).

<a id="entry-a1ab47fb3a5250"></a>

### `unedit() → void`

[line_edit.cpp, строка 92](../source/scene/f0268e004e8d54.html#f2)

Позволяет выйти из режима редактирования, сохраняя фокус.

## Свойства

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_horizontal_alignment` · Чтение `get_horizontal_alignment` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Горизонтальное выравнивание текста.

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

<a id="entry-a62ea9e4ae734c"></a>

### `caret_column`

Тип `int` · Запись `set_caret_column` · Чтение `get_caret_column` · По умолчанию `0`

Положение столбца курсора внутри [LineEdit](type-LineEdit.md). Если установлено, текст может прокручиваться, чтобы вместить его.

<a id="entry-e8729855675382"></a>

### `caret_force_displayed`

Тип `bool` · Запись `set_caret_force_displayed` · Чтение `is_caret_force_displayed` · По умолчанию `false`

Если `true`, [LineEdit](type-LineEdit.md) всегда будет отображать курсор, даже если редактирование не выполняется или фокус потерян.

<a id="entry-96cb3ad80941a0"></a>

### `caret_mid_grapheme`

Тип `bool` · Запись `set_caret_mid_grapheme_enabled` · Чтение `is_caret_mid_grapheme_enabled` · По умолчанию `false`

Разрешить перемещение курсора, выбор и удаление отдельных компонентов составного символа.
**Примечание:** `Backspace` всегда удаляет отдельные компоненты составного символа.

<a id="entry-165728aead4f64"></a>

### `clear_button_enabled`

Тип `bool` · Запись `set_clear_button_enabled` · Чтение `is_clear_button_enabled` · По умолчанию `false`

Если `true`, [LineEdit](type-LineEdit.md) отобразит кнопку очистки, если `text` не пуст, что можно использовать для быстрой очистки текста.

<a id="entry-6bba396e881881"></a>

### `context_menu_enabled`

Тип `bool` · Запись `set_context_menu_enabled` · Чтение `is_context_menu_enabled` · По умолчанию `true`

Если `true`, при щелчке правой кнопкой мыши появится контекстное меню.

<a id="entry-13ca6f023788be"></a>

### `deselect_on_focus_loss_enabled`

Тип `bool` · Запись `set_deselect_on_focus_loss_enabled` · Чтение `is_deselect_on_focus_loss_enabled` · По умолчанию `true`

Если `true`, выделенный текст будет снят с выделения при потере фокуса.

<a id="entry-bee04abf1d645c"></a>

### `drag_and_drop_selection_enabled`

Тип `bool` · Запись `set_drag_and_drop_selection_enabled` · Чтение `is_drag_and_drop_selection_enabled` · По умолчанию `true`

Если `true`, разрешено перетаскивание выделенного текста.

<a id="entry-fbb78a164c894c"></a>

### `draw_control_chars`

Тип `bool` · Запись `set_draw_control_chars` · Чтение `get_draw_control_chars` · По умолчанию `false`

Если `true`, отображаются управляющие символы.

<a id="entry-76511f7980edcb"></a>

### `editable`

Тип `bool` · Запись `set_editable` · Чтение `is_editable` · По умолчанию `true` · keywords `readonly, disabled, enabled`

Если `false`, существующий текст не может быть изменен и новый текст не может быть добавлен.

<a id="entry-eaf6ce99047c95"></a>

### `emoji_menu_enabled`

Тип `bool` · Запись `set_emoji_menu_enabled` · Чтение `is_emoji_menu_enabled` · По умолчанию `true`

Если `true`, меню «Эмодзи и символы» включено.

<a id="entry-1e62108aa0eaee"></a>

### `expand_to_text_length`

Тип `bool` · Запись `set_expand_to_text_length_enabled` · Чтение `is_expand_to_text_length_enabled` · По умолчанию `false`

Если `true`, ширина [LineEdit](type-LineEdit.md) увеличится и останется длиннее, чем `text`. Он **не** сожмется, если `text` будет сокращен.

<a id="entry-e3cf2743fa2bc3"></a>

### `flat`

Тип `bool` · Запись `set_flat` · Чтение `is_flat` · По умолчанию `false`

Если `true`, [LineEdit](type-LineEdit.md) не отображает оформление.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для LineEdit.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-8e7b3afccf65c1"></a>

### `icon_expand_mode`

Тип `int` · Запись `set_icon_expand_mode` · Чтение `get_icon_expand_mode` · Перечисление `LineEdit.ExpandMode` · По умолчанию `0`

Определите поведение масштабирования для `right_icon`.

<a id="entry-2398b120e3238a"></a>

### `keep_editing_on_text_submit`

Тип `bool` · Запись `set_keep_editing_on_text_submit` · Чтение `is_editing_kept_on_text_submit` · По умолчанию `false`

Если `true`, [LineEdit](type-LineEdit.md) не выйдет из режима редактирования, если текст отправлен нажатием действия `ui_text_submit` (по умолчанию: `Enter` или `Kp Enter`).

<a id="entry-c9a4de030c8507"></a>

### `language`

Тип `String` · Запись `set_language` · Чтение `get_language` · По умолчанию `""`

Код языка, используемый алгоритмами переноса строк и форматирования текста. Если оставить поле пустым, будет использоваться текущая локаль.

<a id="entry-4fba157880f81e"></a>

### `max_length`

Тип `int` · Запись `set_max_length` · Чтение `get_max_length` · По умолчанию `0`

Максимальное количество символов, которое можно ввести в [LineEdit](type-LineEdit.md). Если `0`, ограничений нет.
Если задано ограничение, символы, превышающие `max_length`, обрезаются. Это происходит как с существующим содержимым `text` при установке максимальной длины, так и с новым текстом, вставленным в [LineEdit](type-LineEdit.md), включая вставку.
Если какой-либо введённый текст обрезается, выдаётся сигнал `text_change_rejected` с обрезанной подстрокой в качестве параметра:



```gdscript
text = "Hello world"
max_length = 5
# `text` становится "Hello".
max_length = 10
text += " goodbye"
# `text` становится "Hello good".
# `text_change_rejected` выдается с параметром "bye".
```




```csharp
Text = "Hello world";
MaxLength = 5;
// `Text` становится "Hello".
MaxLength = 10;
Text += " goodbye";
// `Text` становится "Hello good".
// `text_change_rejected` выдается с параметром "bye".
```

<a id="entry-2bbe48f79a6aa2"></a>

### `middle_mouse_paste_enabled`

Тип `bool` · Запись `set_middle_mouse_paste_enabled` · Чтение `is_middle_mouse_paste_enabled` · По умолчанию `true`

Если `false`, использование средней кнопки мыши для вставки буфера обмена будет отключено.
**Примечание:** Этот метод реализован только в Linux.

<a id="entry-930044eb81a4b0"></a>

### `mouse_default_cursor_shape`

Тип `int` · Запись `set_default_cursor_shape` · Чтение `get_default_cursor_shape` · Переопределяет `Control` · Перечисление `Control.CursorShape` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для LineEdit.

Форма курсора по умолчанию для этого элемента управления. Полезно для плагинов Godot и приложений или игр, которые используют системные курсоры мыши.
**Примечание:** В Linux формы могут различаться в зависимости от темы курсора системы.

<a id="entry-85fca03b98a9c7"></a>

### `placeholder_text`

Тип `String` · Запись `set_placeholder` · Чтение `get_placeholder` · По умолчанию `""`

Текст, отображаемый, когда [LineEdit](type-LineEdit.md) пуст. Это **не** значение по умолчанию для [LineEdit](type-LineEdit.md) (см. `text`).

<a id="entry-e48c5654715d15"></a>

### `right_icon`

Тип `Texture2D` · Запись `set_right_icon` · Чтение `get_right_icon`

Устанавливает значок, который будет отображаться в правом конце [LineEdit](type-LineEdit.md), если нет `text`, или всегда, если `clear_button_enabled` установлен в `false`.

<a id="entry-98732fc0c2e03f"></a>

### `right_icon_scale`

Тип `float` · Запись `set_right_icon_scale` · Чтение `get_right_icon_scale` · По умолчанию `1.0`

Коэффициент масштабирования значка, когда для параметра `icon_expand_mode` установлено значение `EXPAND_MODE_FIT_TO_LINE_EDIT`.

<a id="entry-94d5893dca49ff"></a>

### `secret`

Тип `bool` · Запись `set_secret` · Чтение `is_secret` · По умолчанию `false`

Если `true`, каждый символ заменяется секретным символом (см. `secret_character`).

<a id="entry-6e4c63e30d1850"></a>

### `secret_character`

Тип `String` · Запись `set_secret_character` · Чтение `get_secret_character` · По умолчанию `"•"`

Символ, используемый для маскировки секретного ввода. В качестве секретного символа можно использовать только один символ. Если он длиннее одного символа, будет использоваться только первый. Если он пустой, вместо него будет использоваться пробел.

<a id="entry-9378bfb75402f0"></a>

### `select_all_on_focus`

Тип `bool` · Запись `set_select_all_on_focus` · Чтение `is_select_all_on_focus` · По умолчанию `false`

Если `true`, [LineEdit](type-LineEdit.md) выделит весь текст, когда получит фокус.

<a id="entry-717407fc3a70e8"></a>

### `selecting_enabled`

Тип `bool` · Запись `set_selecting_enabled` · Чтение `is_selecting_enabled` · По умолчанию `true`

Если `false`, невозможно выделить текст с помощью мыши или клавиатуры.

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

<a id="entry-567ed06344a635"></a>

### `text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Строковое значение [LineEdit](type-LineEdit.md).
**Примечание:** Изменение текста с использованием этого свойства не будет генерировать сигнал `text_changed`.

<a id="entry-c0b0212f86470d"></a>

### `text_direction`

Тип `int` · Запись `set_text_direction` · Чтение `get_text_direction` · Перечисление `Control.TextDirection` · По умолчанию `0`

Направление написания базового текста.

<a id="entry-b66dd1587cab29"></a>

### `virtual_keyboard_enabled`

Тип `bool` · Запись `set_virtual_keyboard_enabled` · Чтение `is_virtual_keyboard_enabled` · По умолчанию `true`

Если `true`, встроенная виртуальная клавиатура включена на платформах, которые ее поддерживают.

<a id="entry-d9a5fcc4217368"></a>

### `virtual_keyboard_show_on_focus`

Тип `bool` · Запись `set_virtual_keyboard_show_on_focus` · Чтение `get_virtual_keyboard_show_on_focus` · По умолчанию `true`

Если `true`, то собственная виртуальная клавиатура отображается при фокусировке на платформах, которые ее поддерживают.

<a id="entry-b52b5b3c1e4e24"></a>

### `virtual_keyboard_type`

Тип `int` · Запись `set_virtual_keyboard_type` · Чтение `get_virtual_keyboard_type` · Перечисление `LineEdit.VirtualKeyboardType` · По умолчанию `0`

Указывает тип отображаемой виртуальной клавиатуры.

## Элементы темы

<a id="entry-19a24fe729977c"></a>

### `caret_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

Цвет каретки (текстового курсора) [LineEdit](type-LineEdit.md). Его можно установить на полностью прозрачный цвет, чтобы полностью скрыть каретку.

<a id="entry-5923a0091f3c58"></a>

### `clear_button_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цвет, используемый в качестве оттенка по умолчанию для кнопки очистки.

<a id="entry-ca0ec76572d9b8"></a>

### `clear_button_color_pressed`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет, используемый для кнопки очистки при ее нажатии.

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Цвет шрифта по умолч.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста [LineEdit](type-LineEdit.md).

<a id="entry-1e963ea2129595"></a>

### `font_placeholder_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.6)`

Цвет шрифта для `placeholder_text`.

<a id="entry-b53d2ecfe190c8"></a>

### `font_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

Цвет шрифта для выделенного текста (внутри прямоугольника выделения).

<a id="entry-19a82380cef061"></a>

### `font_uneditable_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 0.5)`

Цвет шрифта при редактировании отключен.

<a id="entry-929a88446ff67d"></a>

### `selection_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.5, 0.5, 0.5, 1)`

Цвет прямоугольника выделения.

<a id="entry-f480867d5f3647"></a>

### `caret_width`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Ширина каретки в пикселях. Большие значения можно использовать для улучшения доступности, обеспечивая легкую видимость каретки или для обеспечения согласованности с большим размером шрифта.

<a id="entry-ed61c553818399"></a>

### `minimum_character_width`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Минимальное горизонтальное пространство для текста (не считая кнопку очистки и полей содержимого). Это значение измеряется в количестве символов «M» (т.е. это количество символов «M» может быть отображено без прокрутки).

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

Шрифт, используемый в тексте.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста [LineEdit](type-LineEdit.md).

<a id="entry-58a5bfbb28628d"></a>

### `clear`

Категория темы `icon` · Тип `Texture2D`

Текстура для кнопки очистки. Смотрите `clear_button_enabled`.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Фон используется, когда [LineEdit](type-LineEdit.md) имеет фокус GUI. [Фокус [theme_item] [StyleBox](type-StyleBox.md) отображается *над* базовым [StyleBox](type-StyleBox.md), поэтому следует использовать частично прозрачный [StyleBox](type-StyleBox.md), чтобы базовый [StyleBox](type-StyleBox.md) оставался видимым. [StyleBox](type-StyleBox.md), представляющий контур или подчеркивание, хорошо подходит для этой цели. Чтобы отключить визуальный эффект фокуса, назначьте ресурс [StyleBoxEmpty](type-StyleBoxEmpty.md). Обратите внимание, что отключение визуального эффекта фокуса навредит удобству использования навигации с помощью клавиатуры/контроллера, поэтому это не рекомендуется по соображениям доступности.

<a id="entry-d8f4515963973b"></a>

### `normal`

Категория темы `style` · Тип `StyleBox`

Фон по умолчанию для [LineEdit](type-LineEdit.md).

<a id="entry-f1d8214d67b979"></a>

### `read_only`

Категория темы `style` · Тип `StyleBox` · keywords `enabled, disabled, editable`

Фон используется, когда [LineEdit](type-LineEdit.md) находится в режиме только для чтения (`editable` имеет значение `false`).

## Сигналы

<a id="entry-35938b85c2f0cc"></a>

### `editing_toggled(toggled_on: bool)`

Вызывается, когда [LineEdit](type-LineEdit.md) переключается в режим редактирования или выходит из него.

<a id="entry-bee2ab28ab95c1"></a>

### `text_change_rejected(rejected_substring: String)`

Вызывается при добавлении текста, который выходит за пределы `max_length`. Добавленный текст усекается, чтобы соответствовать `max_length`, а часть, которая не помещается, передается как аргумент`rejected_substring`.

<a id="entry-970b08d10cd995"></a>

### `text_changed(new_text: String)`

Выдается при изменении текста.

<a id="entry-869a42cb45d35a"></a>

### `text_submitted(new_text: String)`

Вызывается, когда пользователь нажимает действие `ui_text_submit` (по умолчанию: `Enter` или `Kp Enter`), когда фокус находится на [LineEdit](type-LineEdit.md).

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

Вставляет текст буфера обмена поверх выделенного текста (или в позицию курсора).
Непечатаемые экранированные символы автоматически удаляются из буфера обмена ОС с помощью `String.strip_escapes`.

<a id="entry-f8ec6b469d4f87"></a>

### `MENU_CLEAR`

Значение `3` · Перечисление `MenuItems`

Стирает весь текст [LineEdit](type-LineEdit.md).

<a id="entry-bc75bd789e2de6"></a>

### `MENU_SELECT_ALL`

Значение `4` · Перечисление `MenuItems`

Выделяет весь текст [LineEdit](type-LineEdit.md).

<a id="entry-95c914720cb2f1"></a>

### `MENU_UNDO`

Значение `5` · Перечисление `MenuItems`

Отменяет предыдущее действие.

<a id="entry-3c309e81a73d45"></a>

### `MENU_REDO`

Значение `6` · Перечисление `MenuItems`

Отменить последнее отмененное действие.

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

<a id="entry-60062704bc397f"></a>

### `KEYBOARD_TYPE_DEFAULT`

Значение `0` · Перечисление `VirtualKeyboardType`

Текстовая виртуальная клавиатура по умолчанию.

<a id="entry-2dc5654efd4d86"></a>

### `KEYBOARD_TYPE_MULTILINE`

Значение `1` · Перечисление `VirtualKeyboardType`

Многострочная виртуальная клавиатура.

<a id="entry-13572985e2a417"></a>

### `KEYBOARD_TYPE_NUMBER`

Значение `2` · Перечисление `VirtualKeyboardType`

Виртуальная цифровая клавиатура, полезная для ввода ПИН-кода.

<a id="entry-e64331a000d825"></a>

### `KEYBOARD_TYPE_NUMBER_DECIMAL`

Значение `3` · Перечисление `VirtualKeyboardType`

Виртуальная цифровая клавиатура, полезная для ввода дробных чисел.

<a id="entry-304a3d0d08024b"></a>

### `KEYBOARD_TYPE_PHONE`

Значение `4` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура для набора номера телефона.

<a id="entry-7910c8e6768966"></a>

### `KEYBOARD_TYPE_EMAIL_ADDRESS`

Значение `5` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура с дополнительными клавишами для облегчения ввода адресов электронной почты.

<a id="entry-ef162afa6a4e23"></a>

### `KEYBOARD_TYPE_PASSWORD`

Значение `6` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура для ввода пароля. На большинстве платформ это должно отключить автозаполнение и автоматическую капитализацию.
**Примечание:** Это не поддерживается в Web. Вместо этого это ведет себя идентично `KEYBOARD_TYPE_DEFAULT`.

<a id="entry-5b793b98b69bbb"></a>

### `KEYBOARD_TYPE_URL`

Значение `7` · Перечисление `VirtualKeyboardType`

Виртуальная клавиатура с дополнительными клавишами для облегчения ввода URL-адресов.

<a id="entry-3596cadc51e4f7"></a>

### `EXPAND_MODE_ORIGINAL_SIZE`

Значение `0` · Перечисление `ExpandMode`

Для правой иконки используйте исходный размер.

<a id="entry-2c585cec25d434"></a>

### `EXPAND_MODE_FIT_TO_TEXT`

Значение `1` · Перечисление `ExpandMode`

Измените размер правой иконки так, чтобы он соответствовал размеру текста.

<a id="entry-47306e43fbc9da"></a>

### `EXPAND_MODE_FIT_TO_LINE_EDIT`

Значение `2` · Перечисление `ExpandMode`

Измените размер правой иконки, чтобы она соответствовала размеру окна LineEdit.

## Дополнительные методы в дампе Windows

<a id="entry-fba723827101a5"></a>

### `set_horizontal_alignment(alignment: enum::HorizontalAlignment) → void`

[line_edit.cpp, строка 1077](../source/scene/f0268e004e8d54.html#f21)

Записывает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b01f1ffe0f48f"></a>

### `get_horizontal_alignment() → enum::HorizontalAlignment`

[line_edit.cpp, строка 1088](../source/scene/f0268e004e8d54.html#f22)

Возвращает значение свойства `alignment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3a431d3d5a49bb"></a>

### `set_keep_editing_on_text_submit(enable: bool) → void`

[line_edit.cpp, строка 116](../source/scene/f0268e004e8d54.html#f4)

Записывает значение свойства `keep_editing_on_text_submit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3242116efe198e"></a>

### `is_editing_kept_on_text_submit() → bool`

[line_edit.cpp, строка 120](../source/scene/f0268e004e8d54.html#f5)

Возвращает значение свойства `keep_editing_on_text_submit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[line_edit.cpp, строка 2144](../source/scene/f0268e004e8d54.html#f60)

Записывает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[line_edit.cpp, строка 2267](../source/scene/f0268e004e8d54.html#f74)

Возвращает значение свойства `text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-70b9d3f4bb6399"></a>

### `get_draw_control_chars() → bool`

[line_edit.cpp, строка 2215](../source/scene/f0268e004e8d54.html#f67)

Возвращает значение свойства `draw_control_chars`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-34064744862518"></a>

### `set_draw_control_chars(enable: bool) → void`

[line_edit.cpp, строка 2204](../source/scene/f0268e004e8d54.html#f66)

Записывает значение свойства `draw_control_chars`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4055960d08f162"></a>

### `set_text_direction(direction: enum::Control.TextDirection) → void`

[line_edit.cpp, строка 2169](../source/scene/f0268e004e8d54.html#f62)

Записывает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1916ae04c67d1e"></a>

### `get_text_direction() → enum::Control.TextDirection`

[line_edit.cpp, строка 2188](../source/scene/f0268e004e8d54.html#f63)

Возвращает значение свойства `text_direction`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fed4ddce62fb04"></a>

### `set_language(language: String) → void`

[line_edit.cpp, строка 2192](../source/scene/f0268e004e8d54.html#f64)

Записывает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d53e5947800fe4"></a>

### `get_language() → String`

[line_edit.cpp, строка 2200](../source/scene/f0268e004e8d54.html#f65)

Возвращает значение свойства `language`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a3b097d42b15d7"></a>

### `set_structured_text_bidi_override(parser: enum::TextServer.StructuredTextParser) → void`

[line_edit.cpp, строка 2219](../source/scene/f0268e004e8d54.html#f68)

Записывает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7bab62e5d82604"></a>

### `get_structured_text_bidi_override() → enum::TextServer.StructuredTextParser`

[line_edit.cpp, строка 2227](../source/scene/f0268e004e8d54.html#f69)

Возвращает значение свойства `structured_text_bidi_override`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3d933d56d972e3"></a>

### `set_structured_text_bidi_override_options(args: Array) → void`

[line_edit.cpp, строка 2231](../source/scene/f0268e004e8d54.html#f70)

Записывает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d1964c909961c3"></a>

### `get_structured_text_bidi_override_options() → Array`

[line_edit.cpp, строка 2237](../source/scene/f0268e004e8d54.html#f71)

Возвращает значение свойства `structured_text_bidi_override_options`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-80b122142688d7"></a>

### `set_placeholder(text: String) → void`

[line_edit.cpp, строка 2271](../source/scene/f0268e004e8d54.html#f75)

Записывает значение свойства `placeholder_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2d0847ba517c34"></a>

### `get_placeholder() → String`

[line_edit.cpp, строка 2283](../source/scene/f0268e004e8d54.html#f76)

Возвращает значение свойства `placeholder_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4fb6aaf940359b"></a>

### `set_caret_column(position: int) → void`

[line_edit.cpp, строка 2287](../source/scene/f0268e004e8d54.html#f77)

Записывает значение свойства `caret_column`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8ee5288666c11"></a>

### `get_caret_column() → int`

[line_edit.cpp, строка 2390](../source/scene/f0268e004e8d54.html#f78)

Возвращает значение свойства `caret_column`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-89c512edb98cfc"></a>

### `set_expand_to_text_length_enabled(enabled: bool) → void`

[line_edit.cpp, строка 2892](../source/scene/f0268e004e8d54.html#f115)

Записывает значение свойства `expand_to_text_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-de550a1e65df11"></a>

### `is_expand_to_text_length_enabled() → bool`

[line_edit.cpp, строка 2898](../source/scene/f0268e004e8d54.html#f116)

Возвращает значение свойства `expand_to_text_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3c7ba1eda3b412"></a>

### `set_caret_blink_enabled(enabled: bool) → void`

[line_edit.cpp, строка 2027](../source/scene/f0268e004e8d54.html#f49)

Записывает значение свойства `caret_blink`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f9058c8c0d48db"></a>

### `is_caret_blink_enabled() → bool`

[line_edit.cpp, строка 2023](../source/scene/f0268e004e8d54.html#f48)

Возвращает значение свойства `caret_blink`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a4d419f6052a1f"></a>

### `set_caret_mid_grapheme_enabled(enabled: bool) → void`

[line_edit.cpp, строка 2015](../source/scene/f0268e004e8d54.html#f46)

Записывает значение свойства `caret_mid_grapheme`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfc64d3541f708"></a>

### `is_caret_mid_grapheme_enabled() → bool`

[line_edit.cpp, строка 2019](../source/scene/f0268e004e8d54.html#f47)

Возвращает значение свойства `caret_mid_grapheme`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e6642d8fa4324"></a>

### `set_caret_force_displayed(enabled: bool) → void`

[line_edit.cpp, строка 2048](../source/scene/f0268e004e8d54.html#f51)

Записывает значение свойства `caret_force_displayed`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-791098d660b72e"></a>

### `is_caret_force_displayed() → bool`

[line_edit.cpp, строка 2044](../source/scene/f0268e004e8d54.html#f50)

Возвращает значение свойства `caret_force_displayed`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c9a458ec7339ea"></a>

### `set_caret_blink_interval(interval: float) → void`

[line_edit.cpp, строка 2063](../source/scene/f0268e004e8d54.html#f53)

Записывает значение свойства `caret_blink_interval`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d26cc75332dbf"></a>

### `get_caret_blink_interval() → float`

[line_edit.cpp, строка 2059](../source/scene/f0268e004e8d54.html#f52)

Возвращает значение свойства `caret_blink_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b7be41a67977a7"></a>

### `set_max_length(chars: int) → void`

[line_edit.cpp, строка 2535](../source/scene/f0268e004e8d54.html#f92)

Записывает значение свойства `max_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-123211c09e46e4"></a>

### `get_max_length() → int`

[line_edit.cpp, строка 2541](../source/scene/f0268e004e8d54.html#f93)

Возвращает значение свойства `max_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fc2a41effaaeaa"></a>

### `set_editable(enabled: bool) → void`

[line_edit.cpp, строка 2580](../source/scene/f0268e004e8d54.html#f96)

Записывает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-70a0e85d728611"></a>

### `is_editable() → bool`

[line_edit.cpp, строка 2604](../source/scene/f0268e004e8d54.html#f97)

Возвращает значение свойства `editable`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-917cb7d396a317"></a>

### `set_secret(enabled: bool) → void`

[line_edit.cpp, строка 2608](../source/scene/f0268e004e8d54.html#f98)

Записывает значение свойства `secret`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-adc6705685787b"></a>

### `is_secret() → bool`

[line_edit.cpp, строка 2619](../source/scene/f0268e004e8d54.html#f99)

Возвращает значение свойства `secret`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1b5e59cadb0eb"></a>

### `set_secret_character(character: String) → void`

[line_edit.cpp, строка 2623](../source/scene/f0268e004e8d54.html#f100)

Записывает значение свойства `secret_character`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cc1938ef0d057b"></a>

### `get_secret_character() → String`

[line_edit.cpp, строка 2638](../source/scene/f0268e004e8d54.html#f101)

Возвращает значение свойства `secret_character`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-019a9782b9d35c"></a>

### `set_context_menu_enabled(enable: bool) → void`

[line_edit.cpp, строка 2840](../source/scene/f0268e004e8d54.html#f105)

Записывает значение свойства `context_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ace803c5ad263f"></a>

### `is_context_menu_enabled() → bool`

[line_edit.cpp, строка 2844](../source/scene/f0268e004e8d54.html#f106)

Возвращает значение свойства `context_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fb1fdec2e529c6"></a>

### `set_emoji_menu_enabled(enable: bool) → void`

[line_edit.cpp, строка 2853](../source/scene/f0268e004e8d54.html#f108)

Записывает значение свойства `emoji_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c3e39bf36c5f8"></a>

### `is_emoji_menu_enabled() → bool`

[line_edit.cpp, строка 2859](../source/scene/f0268e004e8d54.html#f109)

Возвращает значение свойства `emoji_menu_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-19e54589b08019"></a>

### `set_backspace_deletes_composite_character_enabled(enable: bool) → void`

[line_edit.cpp, строка 2863](../source/scene/f0268e004e8d54.html#f110)

Записывает значение свойства `backspace_deletes_composite_character_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a92edc128cf025"></a>

### `is_backspace_deletes_composite_character_enabled() → bool`

[line_edit.cpp, строка 2867](../source/scene/f0268e004e8d54.html#f111)

Возвращает значение свойства `backspace_deletes_composite_character_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-232b69068a866e"></a>

### `set_virtual_keyboard_enabled(enable: bool) → void`

[line_edit.cpp, строка 2924](../source/scene/f0268e004e8d54.html#f121)

Записывает значение свойства `virtual_keyboard_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-064eb0d005f6ab"></a>

### `is_virtual_keyboard_enabled() → bool`

[line_edit.cpp, строка 2928](../source/scene/f0268e004e8d54.html#f122)

Возвращает значение свойства `virtual_keyboard_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a5634dd5133dba"></a>

### `set_virtual_keyboard_show_on_focus(show_on_focus: bool) → void`

[line_edit.cpp, строка 2932](../source/scene/f0268e004e8d54.html#f123)

Записывает значение свойства `virtual_keyboard_show_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3ef569730933ae"></a>

### `get_virtual_keyboard_show_on_focus() → bool`

[line_edit.cpp, строка 2936](../source/scene/f0268e004e8d54.html#f124)

Возвращает значение свойства `virtual_keyboard_show_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f9cc06369ec62c"></a>

### `set_virtual_keyboard_type(type: enum::LineEdit.VirtualKeyboardType) → void`

[line_edit.cpp, строка 2940](../source/scene/f0268e004e8d54.html#f125)

Записывает значение свойства `virtual_keyboard_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7dae33988ee847"></a>

### `get_virtual_keyboard_type() → enum::LineEdit.VirtualKeyboardType`

[line_edit.cpp, строка 2944](../source/scene/f0268e004e8d54.html#f126)

Возвращает значение свойства `virtual_keyboard_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f53e3f2a7e0fd8"></a>

### `set_clear_button_enabled(enable: bool) → void`

[line_edit.cpp, строка 2902](../source/scene/f0268e004e8d54.html#f117)

Записывает значение свойства `clear_button_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-efadf6f1a05a0f"></a>

### `is_clear_button_enabled() → bool`

[line_edit.cpp, строка 2912](../source/scene/f0268e004e8d54.html#f118)

Возвращает значение свойства `clear_button_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-efa0762840c935"></a>

### `set_shortcut_keys_enabled(enable: bool) → void`

[line_edit.cpp, строка 2916](../source/scene/f0268e004e8d54.html#f119)

Записывает значение свойства `shortcut_keys_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-92e85eb4d5161b"></a>

### `is_shortcut_keys_enabled() → bool`

[line_edit.cpp, строка 2920](../source/scene/f0268e004e8d54.html#f120)

Возвращает значение свойства `shortcut_keys_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-df27f4c0f5d021"></a>

### `set_middle_mouse_paste_enabled(enable: bool) → void`

[line_edit.cpp, строка 2948](../source/scene/f0268e004e8d54.html#f127)

Записывает значение свойства `middle_mouse_paste_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03d42a777b0d3c"></a>

### `is_middle_mouse_paste_enabled() → bool`

[line_edit.cpp, строка 2952](../source/scene/f0268e004e8d54.html#f128)

Возвращает значение свойства `middle_mouse_paste_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c09bcc7278ec7"></a>

### `set_selecting_enabled(enable: bool) → void`

[line_edit.cpp, строка 2956](../source/scene/f0268e004e8d54.html#f129)

Записывает значение свойства `selecting_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-fedab7d0343aa8"></a>

### `is_selecting_enabled() → bool`

[line_edit.cpp, строка 2968](../source/scene/f0268e004e8d54.html#f130)

Возвращает значение свойства `selecting_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b2584e21940c8a"></a>

### `set_deselect_on_focus_loss_enabled(enable: bool) → void`

[line_edit.cpp, строка 2972](../source/scene/f0268e004e8d54.html#f131)

Записывает значение свойства `deselect_on_focus_loss_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2121d39fc1a119"></a>

### `is_deselect_on_focus_loss_enabled() → bool`

[line_edit.cpp, строка 2983](../source/scene/f0268e004e8d54.html#f132)

Возвращает значение свойства `deselect_on_focus_loss_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4049525e251999"></a>

### `set_drag_and_drop_selection_enabled(enable: bool) → void`

[line_edit.cpp, строка 2987](../source/scene/f0268e004e8d54.html#f133)

Записывает значение свойства `drag_and_drop_selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a98a2fda5be5bf"></a>

### `is_drag_and_drop_selection_enabled() → bool`

[line_edit.cpp, строка 2991](../source/scene/f0268e004e8d54.html#f134)

Возвращает значение свойства `drag_and_drop_selection_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-72f0a949350421"></a>

### `set_right_icon(icon: Texture2D) → void`

[line_edit.cpp, строка 3001](../source/scene/f0268e004e8d54.html#f136)

Записывает значение свойства `right_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d89ba42294cb6"></a>

### `get_right_icon() → Texture2D`

[line_edit.cpp, строка 3021](../source/scene/f0268e004e8d54.html#f137)

Возвращает значение свойства `right_icon`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfdcc6fe8c7c7d"></a>

### `set_icon_expand_mode(mode: enum::LineEdit.ExpandMode) → void`

[line_edit.cpp, строка 3025](../source/scene/f0268e004e8d54.html#f138)

Записывает значение свойства `icon_expand_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-aefa8947ff313a"></a>

### `get_icon_expand_mode() → enum::LineEdit.ExpandMode`

[line_edit.cpp, строка 3036](../source/scene/f0268e004e8d54.html#f139)

Возвращает значение свойства `icon_expand_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-afe4b4ae1b7dd1"></a>

### `set_right_icon_scale(scale: float) → void`

[line_edit.cpp, строка 3040](../source/scene/f0268e004e8d54.html#f140)

Записывает значение свойства `right_icon_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f2a2897439b27c"></a>

### `get_right_icon_scale() → float`

[line_edit.cpp, строка 3050](../source/scene/f0268e004e8d54.html#f141)

Возвращает значение свойства `right_icon_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e43501b2db0e13"></a>

### `set_flat(enabled: bool) → void`

[line_edit.cpp, строка 3054](../source/scene/f0268e004e8d54.html#f142)

Записывает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b85ad620d2f049"></a>

### `is_flat() → bool`

[line_edit.cpp, строка 3061](../source/scene/f0268e004e8d54.html#f143)

Возвращает значение свойства `flat`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-7361bb3267f925"></a>

### `set_select_all_on_focus(enabled: bool) → void`

[line_edit.cpp, строка 3065](../source/scene/f0268e004e8d54.html#f144)

Записывает значение свойства `select_all_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1d9b927c8f7a9c"></a>

### `is_select_all_on_focus() → bool`

[line_edit.cpp, строка 3069](../source/scene/f0268e004e8d54.html#f145)

Возвращает значение свойства `select_all_on_focus`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/line_edit.compat.inc](../source/scene/7eb377b04be82b.html)
- [scene/gui/line_edit.cpp](../source/scene/f0268e004e8d54.html)
