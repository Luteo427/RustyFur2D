# ItemList

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ItemList.xml)

Вертикальный список выбираемых элементов с одним или несколькими столбцами.

Этот элемент управления предоставляет вертикальный список выбираемых элементов, которые могут находиться в одном или нескольких столбцах, причем каждый элемент имеет параметры для текста и значка. Подсказки поддерживаются и могут быть разными для каждого элемента в списке.
Выбираемые элементы в списке можно выбирать или отменять выбор, а также можно включить множественный выбор. Выбор правой кнопкой мыши также может быть включен, чтобы разрешить использование всплывающих контекстных меню. Элементы также можно «активировать», дважды щелкнув их или нажав `Enter`.
Текст элемента поддерживает только однострочные строки. Символы новой строки (например, `\n`) в строке не будут создавать новую строку. Перенос текста включен в режиме `ICON_MODE_TOP`, но ширина столбца по умолчанию регулируется так, чтобы полностью соответствовать его содержимому. Вам необходимо установить `fixed_column_width` больше нуля, чтобы перенести текст.
Все методы `set_*` допускают отрицательные индексы элементов, т. е. `-1` для доступа к последнему элементу, `-2` для выбора предпоследнего элемента и т. д.
**Инкрементный поиск:** Как и [PopupMenu](type-PopupMenu.md) и [Tree](type-Tree.md), [ItemList](type-ItemList.md) поддерживает поиск в списке, пока элемент управления находится в фокусе. Нажмите клавишу, которая совпадает с первой буквой имени элемента, чтобы выбрать первый элемент, начинающийся с данной буквы. После этого есть два способа выполнить инкрементный поиск: 1) Нажмите ту же клавишу еще раз до истечения времени ожидания, чтобы выбрать следующий элемент, начинающийся с той же буквы. 2) Нажмите клавиши с буквами, которые совпадают с оставшейся частью слова до истечения времени ожидания, чтобы сопоставить, чтобы выбрать нужный элемент напрямую. Оба эти действия будут сброшены к началу списка, если время ожидания прошло с момента регистрации последнего нажатия клавиши. Вы можете настроить длительность тайм-аута, изменив `ProjectSettings.gui/timers/incremental_search_max_interval_msec`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-1ac3f4aa1d8e80"></a>

### `add_icon_item(icon: Texture2D, selectable: bool = true) → int`

[item_list.cpp, строка 79](../source/scene/8cbdaea9611795.html#f2)

Добавляет элемент в список элементов без текста, только значок. Возвращает индекс добавленного элемента.

<a id="entry-cd9ccb2d76f3fb"></a>

### `add_item(text: String, icon: Texture2D = null, selectable: bool = true) → int`

[item_list.cpp, строка 61](../source/scene/8cbdaea9611795.html#f1)

Добавляет элемент в список элементов с указанным текстом. Возвращает индекс добавленного элемента.
Укажите `icon` или используйте `null` в качестве `icon` для элемента списка без значка.
Если `selectable` равен `true`, элемент списка будет доступен для выбора.

<a id="entry-42f7892b189c5b"></a>

### `center_on_current(center_verically: bool = true, center_horizontally: bool = true) → void`

[item_list.cpp, строка 1190](../source/scene/8cbdaea9611795.html#f66)

Гарантирует видимость текущего выбранного элемента (первого выбранного элемента, если включен множественный выбор), корректируя положение прокрутки по мере необходимости, чтобы по возможности разместить элемент в центре списка. См. также `ensure_current_is_visible`.
Завершится с ошибкой, если оба аргумента имеют значение `false`.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[item_list.cpp, строка 575](../source/scene/8cbdaea9611795.html#f45)

Удаляет все элементы из списка.

<a id="entry-4884644f2fe124"></a>

### `deselect(idx: int) → void`

[item_list.cpp, строка 456](../source/scene/8cbdaea9611795.html#f36)

Гарантирует, что элемент, связанный с указанным индексом, не будет выбран.

<a id="entry-971acb6f745ec7"></a>

### `deselect_all() → void`

[item_list.cpp, строка 470](../source/scene/8cbdaea9611795.html#f37)

Гарантирует, что не выбрано ни одного элемента.

<a id="entry-295aaaeb515a36"></a>

### `ensure_current_is_visible() → void`

[item_list.cpp, строка 1185](../source/scene/8cbdaea9611795.html#f65)

Гарантирует видимость текущего выбранного элемента (первого выбранного элемента, если включен множественный выбор), корректируя положение прокрутки по мере необходимости. См. также `center_on_current`.

<a id="entry-fa37b9f2abd284"></a>

### `force_update_list_size() → void`

[item_list.cpp, строка 1767](../source/scene/8cbdaea9611795.html#f78)

Принудительно обновляет размер списка на основе его элементов. Это происходит автоматически, когда изменяется размер элементов или другие соответствующие параметры, такие как `auto_height`. Метод можно использовать для запуска обновления перед следующим проходом отрисовки.

<a id="entry-154551cb23ce76"></a>

### `get_h_scroll_bar() → HScrollBar`

[item_list.h, строка 351](../source/scene/13db6cce9d3309.html#f9)

Возвращает горизонтальную полосу прокрутки.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-e548bd4e53aebd"></a>

### `get_item_at_position(position: Vector2, exact: bool = false) → int`

[item_list.cpp, строка 2003](../source/scene/8cbdaea9611795.html#f83)

Модификаторы `const`

Возвращает индекс элемента в указанной `position`.
Если в этой точке нет элемента, будет возвращено -1, если `exact` равен `true`, а в противном случае будет возвращен ближайший индекс элемента.
**Примечание:** Возвращаемое значение ненадежно, если вызывается сразу после изменения [ItemList](type-ItemList.md), до того, как он перерисуется в следующем кадре.

<a id="entry-814f9be279192e"></a>

### `get_item_auto_translate_mode(idx: int) → int`

[item_list.cpp, строка 167](../source/scene/8cbdaea9611795.html#f10)

Модификаторы `const`

Перечисление результата `Node.AutoTranslateMode`

Возвращает режим автоматического перевода элемента.

<a id="entry-77e72ccd28c433"></a>

### `get_item_custom_bg_color(idx: int) → Color`

[item_list.cpp, строка 316](../source/scene/8cbdaea9611795.html#f24)

Модификаторы `const`

Возвращает пользовательский цвет фона элемента, указанного индексом `idx`.

<a id="entry-2f038234561c41"></a>

### `get_item_custom_fg_color(idx: int) → Color`

[item_list.cpp, строка 336](../source/scene/8cbdaea9611795.html#f26)

Модификаторы `const`

Возвращает пользовательский цвет переднего плана элемента, указанного индексом `idx`.

<a id="entry-5f82579c44ad2f"></a>

### `get_item_icon(idx: int) → Texture2D`

[item_list.cpp, строка 234](../source/scene/8cbdaea9611795.html#f16)

Модификаторы `const`

Возвращает значок, связанный с указанным индексом.

<a id="entry-4c4e42b39142a8"></a>

### `get_item_icon_modulate(idx: int) → Color`

[item_list.cpp, строка 296](../source/scene/8cbdaea9611795.html#f22)

Модификаторы `const`

Возвращает [Color](type-Color.md) значка, модулирующего элемента по указанному индексу.

<a id="entry-d4b3cad47c483e"></a>

### `get_item_icon_region(idx: int) → Rect2`

[item_list.cpp, строка 276](../source/scene/8cbdaea9611795.html#f20)

Модификаторы `const`

Возвращает область используемой иконки элемента. Будет использована вся иконка, если область не имеет области.

<a id="entry-d1ebedb34f048b"></a>

### `get_item_language(idx: int) → String`

[item_list.cpp, строка 148](../source/scene/8cbdaea9611795.html#f8)

Модификаторы `const`

Возвращает код языка текста элемента.

<a id="entry-b7c5b2304b1d19"></a>

### `get_item_metadata(idx: int) → Variant`

[item_list.cpp, строка 424](../source/scene/8cbdaea9611795.html#f34)

Модификаторы `const`

Возвращает значение метаданных указанного индекса.

<a id="entry-6dd939ff28d0b5"></a>

### `get_item_rect(idx: int, expand: bool = true) → Rect2`

[item_list.cpp, строка 342](../source/scene/8cbdaea9611795.html#f27)

Модификаторы `const`

Возвращает положение и размер элемента с указанным индексом в системе координат узла [ItemList](type-ItemList.md). Если `expand` равен `true`, последний столбец расширяется, чтобы заполнить оставшуюся часть строки.
**Примечание:** Возвращаемое значение ненадежно, если вызывается сразу после изменения [ItemList](type-ItemList.md), до того, как он перерисуется в следующем кадре.

<a id="entry-baecbf3cde64f5"></a>

### `get_item_text(idx: int) → String`

[item_list.cpp, строка 111](../source/scene/8cbdaea9611795.html#f4)

Модификаторы `const`

Возвращает текст, связанный с указанным индексом.

<a id="entry-5e77824c38ad93"></a>

### `get_item_text_direction(idx: int) → int`

[item_list.cpp, строка 130](../source/scene/8cbdaea9611795.html#f6)

Модификаторы `const`

Перечисление результата `Control.TextDirection`

Возвращает базовое направление написания текста элемента.

<a id="entry-394158f151f20d"></a>

### `get_item_tooltip(idx: int) → String`

[item_list.cpp, строка 205](../source/scene/8cbdaea9611795.html#f14)

Модификаторы `const`

Возвращает подсказку, связанную с указанным индексом.

<a id="entry-d17ef20c281718"></a>

### `get_selected_items() → PackedInt32Array`

[item_list.cpp, строка 2155](../source/scene/8cbdaea9611795.html#f97)

Возвращает массив с индексами выбранных элементов.

<a id="entry-3cd28db7e84358"></a>

### `get_v_scroll_bar() → VScrollBar`

[item_list.h, строка 350](../source/scene/13db6cce9d3309.html#f8)

Возвращает вертикальную полосу прокрутки.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-7743588a41e26e"></a>

### `is_anything_selected() → bool`

[item_list.cpp, строка 2168](../source/scene/8cbdaea9611795.html#f98)

Возвращает `true`, если выбран один или несколько элементов.

<a id="entry-4ff2696ba10d72"></a>

### `is_item_disabled(idx: int) → bool`

[item_list.cpp, строка 404](../source/scene/8cbdaea9611795.html#f32)

Модификаторы `const`

Возвращает `true`, если элемент по указанному индексу отключен.

<a id="entry-882adde02d00d3"></a>

### `is_item_icon_transposed(idx: int) → bool`

[item_list.cpp, строка 255](../source/scene/8cbdaea9611795.html#f18)

Модификаторы `const`

Возвращает `true`, если значок элемента будет отрисован транспонированным, т. е. оси X и Y поменяются местами.

<a id="entry-1b652f430e2184"></a>

### `is_item_selectable(idx: int) → bool`

[item_list.cpp, строка 383](../source/scene/8cbdaea9611795.html#f30)

Модификаторы `const`

Возвращает `true`, если элемент по указанному индексу можно выбрать.

<a id="entry-96967786ca16b8"></a>

### `is_item_tooltip_enabled(idx: int) → bool`

[item_list.cpp, строка 184](../source/scene/8cbdaea9611795.html#f12)

Модификаторы `const`

Возвращает `true`, если подсказка включена для указанного индекса элемента.

<a id="entry-9b602d1925229f"></a>

### `is_selected(idx: int) → bool`

[item_list.cpp, строка 486](../source/scene/8cbdaea9611795.html#f38)

Модификаторы `const`

Возвращает `true`, если элемент с указанным индексом в данный момент выбран.

<a id="entry-60449f4534ad6c"></a>

### `move_item(from_idx: int, to_idx: int) → void`

[item_list.cpp, строка 512](../source/scene/8cbdaea9611795.html#f41)

Перемещает элемент из индекса `from_idx` в `to_idx`.

<a id="entry-df1bcfff13730c"></a>

### `remove_item(idx: int) → void`

[item_list.cpp, строка 557](../source/scene/8cbdaea9611795.html#f44)

Удаляет элемент, указанный индексом `idx`, из списка.

<a id="entry-82d0cc3b932e43"></a>

### `select(idx: int, single: bool = true) → void`

[item_list.cpp, строка 429](../source/scene/8cbdaea9611795.html#f35)

Выбирает элемент по указанному индексу.
**Примечание:** Этот метод не запускает сигнал выбора элемента.

<a id="entry-bbb95d44ed7f0d"></a>

### `set_item_auto_translate_mode(idx: int, mode: int) → void`

[item_list.cpp, строка 153](../source/scene/8cbdaea9611795.html#f9)

Аргумент `mode` · Перечисление `Node.AutoTranslateMode`

Устанавливает режим автоматического перевода элемента, связанного с указанным индексом.
Элементы используют `Node.AUTO_TRANSLATE_MODE_INHERIT` по умолчанию, которая использует тот же режим автоматического перевода, что и сам [ItemList](type-ItemList.md).

<a id="entry-cd802c6a91b113"></a>

### `set_item_custom_bg_color(idx: int, custom_bg_color: Color) → void`

[item_list.cpp, строка 302](../source/scene/8cbdaea9611795.html#f23)

Устанавливает цвет фона элемента, указанного индексом `idx`, на указанный [Color](type-Color.md).

<a id="entry-203ac0b11bc48a"></a>

### `set_item_custom_fg_color(idx: int, custom_fg_color: Color) → void`

[item_list.cpp, строка 322](../source/scene/8cbdaea9611795.html#f25)

Устанавливает цвет переднего плана элемента, указанного индексом `idx`, на указанный [Color](type-Color.md).

<a id="entry-8a37e050fa14da"></a>

### `set_item_disabled(idx: int, disabled: bool) → void`

[item_list.cpp, строка 388](../source/scene/8cbdaea9611795.html#f31)

Отключает (или включает) элемент по указанному индексу.
Отключенные элементы не могут быть выбраны и не вызывают сигналы активации (при двойном щелчке или нажатии `Enter`).

<a id="entry-67eadcd6539f1d"></a>

### `set_item_icon(idx: int, icon: Texture2D) → void`

[item_list.cpp, строка 210](../source/scene/8cbdaea9611795.html#f15)

Устанавливает (или заменяет) [Texture2D](type-Texture2D.md) значка, связанного с указанным индексом.

<a id="entry-c2189de302280f"></a>

### `set_item_icon_modulate(idx: int, modulate: Color) → void`

[item_list.cpp, строка 282](../source/scene/8cbdaea9611795.html#f21)

Устанавливает модулирующий [Color](type-Color.md) элемента, связанного с указанным индексом.

<a id="entry-c25c8849ba8aea"></a>

### `set_item_icon_region(idx: int, rect: Rect2) → void`

[item_list.cpp, строка 261](../source/scene/8cbdaea9611795.html#f19)

Устанавливает область используемой иконки элемента. Будет использоваться вся иконка, если область не имеет области.

<a id="entry-d83ca1091802d4"></a>

### `set_item_icon_transposed(idx: int, transposed: bool) → void`

[item_list.cpp, строка 240](../source/scene/8cbdaea9611795.html#f17)

Устанавливает, будет ли значок элемента отображаться транспонированным.

<a id="entry-785e1f7b0dca2b"></a>

### `set_item_language(idx: int, language: String) → void`

[item_list.cpp, строка 135](../source/scene/8cbdaea9611795.html#f7)

Устанавливает языковой код текста для элемента по заданному индексу равным `language`. Это используется для алгоритмов переноса строк и формирования текста. Если `language` пусто, используется текущая локаль.

<a id="entry-734043e547e021"></a>

### `set_item_metadata(idx: int, metadata: Variant) → void`

[item_list.cpp, строка 409](../source/scene/8cbdaea9611795.html#f33)

Задает значение (любого типа), которое будет сохранено вместе с элементом, связанным с указанным индексом.

<a id="entry-2c3be6c249526b"></a>

### `set_item_selectable(idx: int, selectable: bool) → void`

[item_list.cpp, строка 372](../source/scene/8cbdaea9611795.html#f29)

Разрешает или запрещает выбор элемента, связанного с указанным индексом.

<a id="entry-48f94494dab529"></a>

### `set_item_text(idx: int, text: String) → void`

[item_list.cpp, строка 93](../source/scene/8cbdaea9611795.html#f3)

Устанавливает текст элемента, связанного с указанным индексом.

<a id="entry-cc85693dfd0887"></a>

### `set_item_text_direction(idx: int, direction: int) → void`

[item_list.cpp, строка 116](../source/scene/8cbdaea9611795.html#f5)

Аргумент `direction` · Перечисление `Control.TextDirection`

Устанавливает базовое направление написания текста элемента.

<a id="entry-18a11cc36cabf9"></a>

### `set_item_tooltip(idx: int, tooltip: String) → void`

[item_list.cpp, строка 189](../source/scene/8cbdaea9611795.html#f13)

Устанавливает подсказку для элемента, связанного с указанным индексом.

<a id="entry-2ea4ad5825a481"></a>

### `set_item_tooltip_enabled(idx: int, enable: bool) → void`

[item_list.cpp, строка 172](../source/scene/8cbdaea9611795.html#f11)

Устанавливает, включена ли подсказка для указанного индекса элемента.

<a id="entry-1bf6e5be216b89"></a>

### `sort_items_by_text() → void`

[item_list.cpp, строка 2089](../source/scene/8cbdaea9611795.html#f87)

Сортирует элементы в списке по их тексту.

## Свойства

<a id="entry-49878704c3e29b"></a>

### `allow_reselect`

Тип `bool` · Запись `set_allow_reselect` · Чтение `get_allow_reselect` · По умолчанию `false`

Если `true`, текущий выбранный элемент можно выбрать снова.

<a id="entry-4aa53eb845e50f"></a>

### `allow_rmb_select`

Тип `bool` · Запись `set_allow_rmb_select` · Чтение `get_allow_rmb_select` · По умолчанию `false`

Если `true`, щелчок правой кнопкой мыши может выбирать элементы.

<a id="entry-127a8e9f01bef7"></a>

### `allow_search`

Тип `bool` · Запись `set_allow_search` · Чтение `get_allow_search` · По умолчанию `true`

Если `true`, позволяет осуществлять навигацию по [ItemList](type-ItemList.md) с помощью буквенных клавиш посредством инкрементного поиска.

<a id="entry-8ce491a0af9881"></a>

### `auto_height`

Тип `bool` · Запись `set_auto_height` · Чтение `has_auto_height` · По умолчанию `false`

Если `true`, элемент управления автоматически изменит высоту в соответствии со своим содержимым.

<a id="entry-31025b90a110c2"></a>

### `auto_width`

Тип `bool` · Запись `set_auto_width` · Чтение `has_auto_width` · По умолчанию `false`

Если `true`, элемент управления автоматически изменит ширину в соответствии со своим содержимым.

<a id="entry-d9f7b0a7b24b87"></a>

### `clip_contents`

Тип `bool` · Запись `set_clip_contents` · Чтение `is_clipping_contents` · Переопределяет `Control` · По умолчанию `true`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для ItemList.

Включает, следует ли обрезать отрисовку дочерних элементов на основе [CanvasItem](type-CanvasItem.md) до прямоугольника этого элемента управления. Если `true`, части дочернего элемента, которые будут видны за пределами прямоугольника этого элемента управления, не будут отрисовываться и не будут получать входные данные.

<a id="entry-e6376dcb017154"></a>

### `fixed_column_width`

Тип `int` · Запись `set_fixed_column_width` · Чтение `get_fixed_column_width` · По умолчанию `0`

Ширина, к которой будут скорректированы все столбцы.
Значение ноль отключает корректировку, каждый элемент будет иметь ширину, равную ширине его содержимого, а столбцы будут иметь неравномерную ширину.

<a id="entry-bb25f6e1fc5898"></a>

### `fixed_icon_size`

Тип `Vector2i` · Запись `set_fixed_icon_size` · Чтение `get_fixed_icon_size` · По умолчанию `Vector2i(0, 0)`

Размер всех значков будет скорректирован.
Если компонент X или Y не больше нуля, размер значка не будет затронут.

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `2`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для ItemList.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-0689d9946d1b9d"></a>

### `icon_mode`

Тип `int` · Запись `set_icon_mode` · Чтение `get_icon_mode` · Перечисление `ItemList.IconMode` · По умолчанию `1`

Положение значка, над текстом или слева от него. См. константы `IconMode`.

<a id="entry-ab744fcd372046"></a>

### `icon_scale`

Тип `float` · Запись `set_icon_scale` · Чтение `get_icon_scale` · По умолчанию `1.0`

Масштаб значка, примененный после `fixed_icon_size` и транспонирования, вступает в силу.

<a id="entry-dd0d6e68f20b91"></a>

### `item_count`

Тип `int` · Запись `set_item_count` · Чтение `get_item_count` · По умолчанию `0`

Количество элементов в списке на данный момент.

<a id="entry-f48bc19c5e1e03"></a>

### `item_{index}/disabled`

Тип `bool` · По умолчанию `false`

Если `true`, элемент по `index` отключен.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-6f529a66d46d89"></a>

### `item_{index}/icon`

Тип `Texture2D`

Значок элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-3d189efd363519"></a>

### `item_{index}/selectable`

Тип `bool` · По умолчанию `true`

Если `true`, то элемент по `index` можно выбрать.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-4b547d107158de"></a>

### `item_{index}/text`

Тип `String` · По умолчанию `""`

Текст элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-a1f05ac33ad33a"></a>

### `max_columns`

Тип `int` · Запись `set_max_columns` · Чтение `get_max_columns` · По умолчанию `1`

Максимальное количество столбцов в списке.
Если больше нуля, содержимое будет разделено между указанными столбцами.
Значение ноль означает неограниченное количество столбцов, т. е. все элементы будут помещены в одну строку.

<a id="entry-ef486032969dba"></a>

### `max_text_lines`

Тип `int` · Запись `set_max_text_lines` · Чтение `get_max_text_lines` · По умолчанию `1`

Максимальное количество строк текста, разрешенное в каждом элементе. Место будет зарезервировано, даже если строк текста недостаточно для отображения.
**Примечание:** Это свойство вступает в силу только тогда, когда `icon_mode` равно `ICON_MODE_TOP`. Чтобы сделать перенос текста, `fixed_column_width` должно быть больше нуля.

<a id="entry-289fbe6b16bd1c"></a>

### `same_column_width`

Тип `bool` · Запись `set_same_column_width` · Чтение `is_same_column_width` · По умолчанию `false`

Будут ли все столбцы иметь одинаковую ширину.
Если `true`, ширина равна наибольшей ширине столбца из всех столбцов.

<a id="entry-f50518b763d33f"></a>

### `scroll_hint_mode`

Тип `int` · Запись `set_scroll_hint_mode` · Чтение `get_scroll_hint_mode` · Перечисление `ItemList.ScrollHintMode` · По умолчанию `0`

Будет отображаться способ отображения подсказок прокрутки (индикаторов, показывающих, что контент все еще можно прокручивать в определенном направлении).

<a id="entry-5287d3d079e738"></a>

### `select_mode`

Тип `int` · Запись `set_select_mode` · Чтение `get_select_mode` · Перечисление `ItemList.SelectMode` · По умолчанию `0`

Позволяет выбрать один или несколько элементов. См. константы `SelectMode`.

<a id="entry-1bfe8fae2e73cd"></a>

### `text_overrun_behavior`

Тип `int` · Запись `set_text_overrun_behavior` · Чтение `get_text_overrun_behavior` · Перечисление `TextServer.OverrunBehavior` · По умолчанию `3`

Поведение обрезки, когда текст выходит за пределы ограничивающего прямоугольника элемента.

<a id="entry-92de7a8b5adf8f"></a>

### `tile_scroll_hint`

Тип `bool` · Запись `set_tile_scroll_hint` · Чтение `is_scroll_hint_tiled` · По умолчанию `false`

Если `true`, текстура подсказки прокрутки будет мозаичной, а не растянутой. См. `scroll_hint_mode`.

<a id="entry-01b511672696f3"></a>

### `wraparound_items`

Тип `bool` · Запись `set_wraparound_items` · Чтение `has_wraparound_items` · По умолчанию `true`

Если `true`, элемент управления автоматически переместит элементы в новую строку, чтобы соответствовать своему содержимому. См. также [HFlowContainer](type-HFlowContainer.md) для этого поведения.
Если `false`, элемент управления добавит горизонтальную полосу прокрутки, чтобы сделать все элементы видимыми.

## Элементы темы

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.65, 0.65, 0.65, 1)`

[Color](type-Color.md) текста элемента по умолчанию.

<a id="entry-89da1e6ad4a101"></a>

### `font_hovered_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.95, 0.95, 0.95, 1)`

[Color](type-Color.md) текста используемый, когда на элемент наведен курсор, но он еще не выбран.

<a id="entry-61e353a9430ac6"></a>

### `font_hovered_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при наведении указателя мыши на элемент и его выборе.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок текстового контура элемента.

<a id="entry-b53d2ecfe190c8"></a>

### `font_selected_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(1, 1, 1, 1)`

[Color](type-Color.md) текста, используемый при выборе элемента, но без наведения курсора.

<a id="entry-fa00557d5a0616"></a>

### `guide_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.7, 0.7, 0.7, 0.25)`

[Color](type-Color.md) направляющей линии. Направляющая линия — это линия, проведенная между каждым рядом элементов.

<a id="entry-f85c367ba296e4"></a>

### `scroll_hint_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

[Color](type-Color.md) используется для модуляции текстуры `scroll_hint`.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное расстояние между элементами.

<a id="entry-711ab81e3b9770"></a>

### `icon_margin`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Расстояние между значком элемента и текстом.

<a id="entry-aff899aada1f71"></a>

### `line_separation`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Вертикальный интервал между строками текста.

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста элемента.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* раза больше значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-efe3066e49da22"></a>

### `v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальное расстояние между элементами.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) текста элемента.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта текста элемента.

<a id="entry-f4a5674df565e6"></a>

### `scroll_hint`

Категория темы `icon` · Тип `Texture2D`

Индикатор, который будет отображаться, когда контент еще можно прокручивать. См. `scroll_hint_mode`.

<a id="entry-7ebeb05e964401"></a>

### `cursor`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется для курсора, когда фокус находится на [ItemList](type-ItemList.md).

<a id="entry-fc991d004e051a"></a>

### `cursor_unfocused`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется для курсора, когда [ItemList](type-ItemList.md) не находится в фокусе.

<a id="entry-3648b9286ce663"></a>

### `focus`

Категория темы `style` · Тип `StyleBox`

Стиль выделения для [ItemList](type-ItemList.md), отображаемый поверх всего остального.

<a id="entry-64a29e036edcc6"></a>

### `hovered`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для наведенных, но не выбранных элементов.

<a id="entry-f47b21955714f8"></a>

### `hovered_selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для наведенных и выбранных элементов, используется, когда [ItemList](type-ItemList.md) не находится в фокусе.

<a id="entry-a3b91e644646db"></a>

### `hovered_selected_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для наведения и выбора элементов, используется, когда фокус находится на [ItemList](type-ItemList.md).

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Стиль фона для [ItemList](type-ItemList.md).

<a id="entry-c1fac8820f75c2"></a>

### `selected`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для выбранных элементов, используется, когда [ItemList](type-ItemList.md) не находится в фокусе.

<a id="entry-2a53334acc64d7"></a>

### `selected_focus`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для выбранных элементов, используется, когда фокус находится на [ItemList](type-ItemList.md).

## Сигналы

<a id="entry-f98e556051bc1b"></a>

### `empty_clicked(at_position: Vector2, mouse_button_index: int)`

Вызывается при любом щелчке мыши в пределах прямоугольника списка, но на пустом месте.
`at_position` — это позиция щелчка в локальной системе координат этого элемента управления.

<a id="entry-0baff5ec28990a"></a>

### `item_activated(index: int)`

Вызывается при активации указанного элемента списка двойным щелчком или нажатием `Enter`.

<a id="entry-d1f60929043d54"></a>

### `item_clicked(index: int, at_position: Vector2, mouse_button_index: int)`

Вызывается при щелчке по указанному элементу списка любой кнопкой мыши.
`at_position` — это позиция щелчка в локальной системе координат этого элемента управления.

<a id="entry-d76601ab2617ec"></a>

### `item_selected(index: int)`

Выдается, когда выбран указанный элемент. Применимо только в режиме одиночного выбора.
`allow_reselect` должен быть включен для повторного выбора элемента.

<a id="entry-9ffbd8b77d6f6a"></a>

### `multi_selected(index: int, selected: bool)`

Генерируется при множественном выборе в списке, допускающем множественный выбор.

## Константы и перечисления

<a id="entry-ecc323f138f2e7"></a>

### `ICON_MODE_TOP`

Значение `0` · Перечисление `IconMode`

Значок рисуется над текстом.

<a id="entry-fded2a0c798c32"></a>

### `ICON_MODE_LEFT`

Значение `1` · Перечисление `IconMode`

Значок рисуется слева от текста.

<a id="entry-0fe4786fa7a73f"></a>

### `SELECT_SINGLE`

Значение `0` · Перечисление `SelectMode`

Разрешить выбор только одного элемента.

<a id="entry-5bbcb527193697"></a>

### `SELECT_MULTI`

Значение `1` · Перечисление `SelectMode`

Позволяет выбрать несколько элементов, удерживая `Ctrl` или `Shift`.

<a id="entry-ed1a50f2d215c7"></a>

### `SELECT_TOGGLE`

Значение `2` · Перечисление `SelectMode`

Позволяет выбирать несколько элементов, включая и выключая их.

<a id="entry-8e5971431bbb4a"></a>

### `SCROLL_HINT_MODE_DISABLED`

Значение `0` · Перечисление `ScrollHintMode`

Подсказки при прокрутке никогда не будут отображаться.

<a id="entry-f9592bb77d97ee"></a>

### `SCROLL_HINT_MODE_BOTH`

Значение `1` · Перечисление `ScrollHintMode`

Подсказки при прокрутке будут отображаться вверху и внизу.

<a id="entry-f59e234e4e24d6"></a>

### `SCROLL_HINT_MODE_TOP`

Значение `2` · Перечисление `ScrollHintMode`

Будет отображаться только подсказка прокрутки вверху.

<a id="entry-a79634360388f0"></a>

### `SCROLL_HINT_MODE_BOTTOM`

Значение `3` · Перечисление `ScrollHintMode`

Будет отображаться только подсказка прокрутки внизу экрана.

## Дополнительные методы в дампе Windows

<a id="entry-cab243f85c2bbd"></a>

### `set_item_count(count: int) → void`

[item_list.cpp, строка 530](../source/scene/8cbdaea9611795.html#f42)

Записывает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd3dc5be0c778"></a>

### `get_item_count() → int`

[item_list.cpp, строка 553](../source/scene/8cbdaea9611795.html#f43)

Возвращает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f185c7fe1bed62"></a>

### `set_fixed_column_width(width: int) → void`

[item_list.cpp, строка 592](../source/scene/8cbdaea9611795.html#f46)

Записывает значение свойства `fixed_column_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-10eff62511f2e3"></a>

### `get_fixed_column_width() → int`

[item_list.cpp, строка 604](../source/scene/8cbdaea9611795.html#f47)

Возвращает значение свойства `fixed_column_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5b4b7d73c30b3e"></a>

### `set_same_column_width(enable: bool) → void`

[item_list.cpp, строка 608](../source/scene/8cbdaea9611795.html#f48)

Записывает значение свойства `same_column_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-543624fa638bc1"></a>

### `is_same_column_width() → bool`

[item_list.cpp, строка 618](../source/scene/8cbdaea9611795.html#f49)

Возвращает значение свойства `same_column_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2eb04fde2ce643"></a>

### `set_max_text_lines(lines: int) → void`

[item_list.cpp, строка 622](../source/scene/8cbdaea9611795.html#f50)

Записывает значение свойства `max_text_lines`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03bcf63acf504a"></a>

### `get_max_text_lines() → int`

[item_list.cpp, строка 640](../source/scene/8cbdaea9611795.html#f51)

Возвращает значение свойства `max_text_lines`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6d692f6ca38bb3"></a>

### `set_max_columns(amount: int) → void`

[item_list.cpp, строка 644](../source/scene/8cbdaea9611795.html#f52)

Записывает значение свойства `max_columns`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-905bf77bc24692"></a>

### `get_max_columns() → int`

[item_list.cpp, строка 657](../source/scene/8cbdaea9611795.html#f53)

Возвращает значение свойства `max_columns`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-98cbab8982e63b"></a>

### `set_select_mode(mode: enum::ItemList.SelectMode) → void`

[item_list.cpp, строка 661](../source/scene/8cbdaea9611795.html#f54)

Записывает значение свойства `select_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-364755258e63d4"></a>

### `get_select_mode() → enum::ItemList.SelectMode`

[item_list.cpp, строка 671](../source/scene/8cbdaea9611795.html#f55)

Возвращает значение свойства `select_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-78823a9a754f30"></a>

### `set_icon_mode(mode: enum::ItemList.IconMode) → void`

[item_list.cpp, строка 675](../source/scene/8cbdaea9611795.html#f56)

Записывает значение свойства `icon_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-108a64f75b06e3"></a>

### `get_icon_mode() → enum::ItemList.IconMode`

[item_list.cpp, строка 691](../source/scene/8cbdaea9611795.html#f57)

Возвращает значение свойства `icon_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-42ed53e6f297b9"></a>

### `set_fixed_icon_size(size: Vector2i) → void`

[item_list.cpp, строка 695](../source/scene/8cbdaea9611795.html#f58)

Записывает значение свойства `fixed_icon_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e56238b568228"></a>

### `get_fixed_icon_size() → Vector2i`

[item_list.cpp, строка 705](../source/scene/8cbdaea9611795.html#f59)

Возвращает значение свойства `fixed_icon_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9191fea0e09f49"></a>

### `set_icon_scale(scale: float) → void`

[item_list.cpp, строка 2139](../source/scene/8cbdaea9611795.html#f95)

Записывает значение свойства `icon_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ab34e2c8cff8e9"></a>

### `get_icon_scale() → float`

[item_list.cpp, строка 2151](../source/scene/8cbdaea9611795.html#f96)

Возвращает значение свойства `icon_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8f437650e41946"></a>

### `set_allow_rmb_select(allow: bool) → void`

[item_list.cpp, строка 2115](../source/scene/8cbdaea9611795.html#f89)

Записывает значение свойства `allow_rmb_select`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1bc1a002aa158c"></a>

### `get_allow_rmb_select() → bool`

[item_list.cpp, строка 2119](../source/scene/8cbdaea9611795.html#f90)

Возвращает значение свойства `allow_rmb_select`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bac16edae5e7e4"></a>

### `set_allow_reselect(allow: bool) → void`

[item_list.cpp, строка 2123](../source/scene/8cbdaea9611795.html#f91)

Записывает значение свойства `allow_reselect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a57db6a03a94f7"></a>

### `get_allow_reselect() → bool`

[item_list.cpp, строка 2127](../source/scene/8cbdaea9611795.html#f92)

Возвращает значение свойства `allow_reselect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1185145f78866"></a>

### `set_allow_search(allow: bool) → void`

[item_list.cpp, строка 2131](../source/scene/8cbdaea9611795.html#f93)

Записывает значение свойства `allow_search`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33c2b46e46a2e8"></a>

### `get_allow_search() → bool`

[item_list.cpp, строка 2135](../source/scene/8cbdaea9611795.html#f94)

Возвращает значение свойства `allow_search`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-885b067c224e2c"></a>

### `set_auto_width(enable: bool) → void`

[item_list.cpp, строка 2194](../source/scene/8cbdaea9611795.html#f101)

Записывает значение свойства `auto_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7a0907dc97af3e"></a>

### `has_auto_width() → bool`

[item_list.cpp, строка 2205](../source/scene/8cbdaea9611795.html#f102)

Возвращает значение свойства `auto_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-42c6fa42c85ae7"></a>

### `set_auto_height(enable: bool) → void`

[item_list.cpp, строка 2209](../source/scene/8cbdaea9611795.html#f103)

Записывает значение свойства `auto_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6847a34667e853"></a>

### `has_auto_height() → bool`

[item_list.cpp, строка 2220](../source/scene/8cbdaea9611795.html#f104)

Возвращает значение свойства `auto_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-ec969882d4271a"></a>

### `set_scroll_hint_mode(scroll_hint_mode: enum::ItemList.ScrollHintMode) → void`

[item_list.cpp, строка 2253](../source/scene/8cbdaea9611795.html#f109)

Записывает значение свойства `scroll_hint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d5eb940b372422"></a>

### `get_scroll_hint_mode() → enum::ItemList.ScrollHintMode`

[item_list.cpp, строка 2262](../source/scene/8cbdaea9611795.html#f110)

Возвращает значение свойства `scroll_hint_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-53ee260daca8ac"></a>

### `set_tile_scroll_hint(tile_scroll_hint: bool) → void`

[item_list.cpp, строка 2266](../source/scene/8cbdaea9611795.html#f111)

Записывает значение свойства `tile_scroll_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-50269f3ac9e3b2"></a>

### `is_scroll_hint_tiled() → bool`

[item_list.cpp, строка 2275](../source/scene/8cbdaea9611795.html#f112)

Возвращает значение свойства `tile_scroll_hint`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-580b2ea613181d"></a>

### `set_text_overrun_behavior(overrun_behavior: enum::TextServer.OverrunBehavior) → void`

[item_list.cpp, строка 2224](../source/scene/8cbdaea9611795.html#f105)

Записывает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4967d8c85ff72b"></a>

### `get_text_overrun_behavior() → enum::TextServer.OverrunBehavior`

[item_list.cpp, строка 2235](../source/scene/8cbdaea9611795.html#f106)

Возвращает значение свойства `text_overrun_behavior`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa0e14b6a66770"></a>

### `set_wraparound_items(enable: bool) → void`

[item_list.cpp, строка 2239](../source/scene/8cbdaea9611795.html#f107)

Записывает значение свойства `wraparound_items`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-50d560c3a6de39"></a>

### `has_wraparound_items() → bool`

[item_list.cpp, строка 2249](../source/scene/8cbdaea9611795.html#f108)

Возвращает значение свойства `wraparound_items`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/item_list.cpp](../source/scene/8cbdaea9611795.html)
- [scene/gui/item_list.h](../source/scene/13db6cce9d3309.html)
