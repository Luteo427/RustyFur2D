# OptionButton

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Button](type-Button.md) → [BaseButton](type-BaseButton.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/OptionButton.xml)

Кнопка, при нажатии на которую открывается раскрывающийся список с вариантами выбора.

[OptionButton](type-OptionButton.md) — это тип кнопки, при нажатии на которую открывается раскрывающийся список с доступными для выбора элементами. Выбранный элемент становится текущим и отображается в виде текста кнопки.
См. также [BaseButton](type-BaseButton.md), содержащий общие свойства и методы, связанные с этим узлом.
**Примечание:** Идентификаторы элементов ограничены 32-битными целыми числами со знаком, а не полными 64 битами [int](type-int.md). Диапазон значений — от `-2^31` до `2^31 - 1`, то есть от `-2147483648` до `2147483647`.
**Примечание:** Свойства `Button.text` и `Button.icon` устанавливаются автоматически в зависимости от выбранного элемента. Их не следует изменять вручную.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-cc3c8a49fa8f07"></a>

### `add_icon_item(texture: Texture2D, label: String, id: int = -1) → void`

[option_button.cpp, строка 211](../source/scene/f53516902cc0ae.html#f7)

Добавляет элемент с иконкой `texture`, текстом `label` и (необязательно) `id`. Если `id` не передан, в качестве идентификатора элемента будет использоваться индекс элемента. Новые элементы добавляются в конец.
**Примечание:** Элемент будет выбран, если других элементов нет.

<a id="entry-6fe693d1302bce"></a>

### `add_item(label: String, id: int = -1) → void`

[option_button.cpp, строка 220](../source/scene/f53516902cc0ae.html#f8)

Добавляет элемент с текстом `label` и (необязательно) `id`. Если `id` не передан, в качестве идентификатора элемента будет использоваться индекс элемента. Новые элементы добавляются в конец.
**Примечание:** Элемент будет выбран, если других элементов нет.

<a id="entry-e4934a8d7c98ca"></a>

### `add_separator(text: String = "") → void`

[option_button.cpp, строка 430](../source/scene/f53516902cc0ae.html#f41)

Добавляет разделитель в список элементов. Разделители помогают группировать элементы и могут быть дополнительно заданы заголовком `text`. Разделителю также назначается индекс, и он добавляется в конец списка элементов.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[option_button.cpp, строка 434](../source/scene/f53516902cc0ae.html#f42)

Очищает все элементы в [OptionButton](type-OptionButton.md).

<a id="entry-814f9be279192e"></a>

### `get_item_auto_translate_mode(idx: int) → int`

[option_button.cpp, строка 306](../source/scene/f53516902cc0ae.html#f22)

Модификаторы `const`

Перечисление результата `Node.AutoTranslateMode`

Возвращает режим автоматического перевода элемента по индексу `idx`.

<a id="entry-5f82579c44ad2f"></a>

### `get_item_icon(idx: int) → Texture2D`

[option_button.cpp, строка 282](../source/scene/f53516902cc0ae.html#f17)

Модификаторы `const`

Возвращает значок элемента по индексу `idx`.

<a id="entry-bd12c513f70786"></a>

### `get_item_id(idx: int) → int`

[option_button.cpp, строка 286](../source/scene/f53516902cc0ae.html#f18)

Модификаторы `const`

Возвращает идентификатор элемента по индексу `idx`.

<a id="entry-cf892d68155b99"></a>

### `get_item_index(id: int) → int`

[option_button.cpp, строка 294](../source/scene/f53516902cc0ae.html#f19)

Модификаторы `const`

Возвращает индекс элемента с указанным `id`.

<a id="entry-b7c5b2304b1d19"></a>

### `get_item_metadata(idx: int) → Variant`

[option_button.cpp, строка 298](../source/scene/f53516902cc0ae.html#f20)

Модификаторы `const`

Извлекает метаданные элемента. Метаданные могут быть любого типа и могут использоваться для хранения дополнительной информации об элементе, например внешнего строкового идентификатора.

<a id="entry-baecbf3cde64f5"></a>

### `get_item_text(idx: int) → String`

[option_button.cpp, строка 278](../source/scene/f53516902cc0ae.html#f16)

Модификаторы `const`

Возвращает текст элемента по индексу `idx`.

<a id="entry-394158f151f20d"></a>

### `get_item_tooltip(idx: int) → String`

[option_button.cpp, строка 302](../source/scene/f53516902cc0ae.html#f21)

Модификаторы `const`

Возвращает подсказку элемента с индексом `idx`.

<a id="entry-0b23c97e7b4bc9"></a>

### `get_popup() → PopupMenu`

[option_button.cpp, строка 553](../source/scene/f53516902cc0ae.html#f53)

Модификаторы `const`

Возвращает [PopupMenu](type-PopupMenu.md), содержащийся в этой кнопке.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `Window.visible`.

<a id="entry-0256927fe0e8cc"></a>

### `get_selectable_item(from_last: bool = false) → int`

[option_button.cpp, строка 356](../source/scene/f53516902cc0ae.html#f27)

Модификаторы `const`

Возвращает индекс первого элемента, который не отключен или не помечен как разделитель. Если `from_last` равен `true`, элементы будут искаться в обратном порядке.
Возвращает `-1`, если элемент не найден.

<a id="entry-6cbc6f8e1e2910"></a>

### `get_selected_id() → int`

[option_button.cpp, строка 533](../source/scene/f53516902cc0ae.html#f50)

Модификаторы `const`

Возвращает идентификатор выбранного элемента или `-1`, если ни один элемент не выбран.

<a id="entry-04121b38ba652d"></a>

### `get_selected_metadata() → Variant`

[option_button.cpp, строка 537](../source/scene/f53516902cc0ae.html#f51)

Модификаторы `const`

Получает метаданные выбранного элемента. Метаданные для элементов можно задать с помощью `set_item_metadata`.

<a id="entry-8d94b83af9bc6c"></a>

### `has_selectable_items() → bool`

[option_button.cpp, строка 348](../source/scene/f53516902cc0ae.html#f26)

Модификаторы `const`

Возвращает `true`, если эта кнопка содержит хотя бы один элемент, который не отключен или не помечен как разделитель.

<a id="entry-4ff2696ba10d72"></a>

### `is_item_disabled(idx: int) → bool`

[option_button.cpp, строка 310](../source/scene/f53516902cc0ae.html#f23)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` отключен.

<a id="entry-3be3d3406251bd"></a>

### `is_item_separator(idx: int) → bool`

[option_button.cpp, строка 314](../source/scene/f53516902cc0ae.html#f24)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` помечен как разделитель.

<a id="entry-df1bcfff13730c"></a>

### `remove_item(idx: int) → void`

[option_button.cpp, строка 545](../source/scene/f53516902cc0ae.html#f52)

Удаляет элемент с индексом `idx`.

<a id="entry-9d0223bae44985"></a>

### `select(idx: int) → void`

[option_button.cpp, строка 525](../source/scene/f53516902cc0ae.html#f48)

Выбирает элемент по индексу и делает его текущим элементом. Это будет работать, даже если элемент отключен.
Передача `-1` в качестве индекса отменяет выбор любого выбранного в данный момент элемента.

<a id="entry-02913e8c4e19f0"></a>

### `set_disable_shortcuts(disabled: bool) → void`

[option_button.cpp, строка 693](../source/scene/f53516902cc0ae.html#f57)

Если `true`, сочетания клавиш отключены и не могут использоваться для активации кнопки.

<a id="entry-bbb95d44ed7f0d"></a>

### `set_item_auto_translate_mode(idx: int, mode: int) → void`

[option_button.cpp, строка 259](../source/scene/f53516902cc0ae.html#f14)

Аргумент `mode` · Перечисление `Node.AutoTranslateMode`

Устанавливает режим автоматического перевода элемента с индексом `idx`.
Элементы используют `Node.AUTO_TRANSLATE_MODE_INHERIT` по умолчанию, который использует тот же режим автоматического перевода, что и сам [OptionButton](type-OptionButton.md).

<a id="entry-8a37e050fa14da"></a>

### `set_item_disabled(idx: int, disabled: bool) → void`

[option_button.cpp, строка 274](../source/scene/f53516902cc0ae.html#f15)

Устанавливает, отключен ли элемент с индексом `idx`.
Отключенные элементы отображаются в раскрывающемся списке по-другому и не могут быть выбраны пользователем. Если текущий выбранный элемент установлен как отключенный, он останется выбранным.

<a id="entry-492f25896033e3"></a>

### `set_item_icon(idx: int, texture: Texture2D) → void`

[option_button.cpp, строка 238](../source/scene/f53516902cc0ae.html#f10)

Устанавливает значок элемента по индексу `idx`.

<a id="entry-940b2734e670fe"></a>

### `set_item_id(idx: int, id: int) → void`

[option_button.cpp, строка 247](../source/scene/f53516902cc0ae.html#f11)

Устанавливает идентификатор (ID) элемента по индексу `idx`.

<a id="entry-734043e547e021"></a>

### `set_item_metadata(idx: int, metadata: Variant) → void`

[option_button.cpp, строка 251](../source/scene/f53516902cc0ae.html#f12)

Устанавливает метаданные элемента. Метаданные могут быть любого типа и могут использоваться для хранения дополнительной информации об элементе, например внешнего строкового идентификатора.

<a id="entry-48f94494dab529"></a>

### `set_item_text(idx: int, text: String) → void`

[option_button.cpp, строка 229](../source/scene/f53516902cc0ae.html#f9)

Устанавливает текст элемента по индексу `idx`.

<a id="entry-18a11cc36cabf9"></a>

### `set_item_tooltip(idx: int, tooltip: String) → void`

[option_button.cpp, строка 255](../source/scene/f53516902cc0ae.html#f13)

Устанавливает подсказку для элемента с индексом `idx`.

<a id="entry-9997b6c3124579"></a>

### `show_popup() → void`

[option_button.cpp, строка 557](../source/scene/f53516902cc0ae.html#f54)

Настраивает положение и размер всплывающего окна для [OptionButton](type-OptionButton.md), затем показывает [PopupMenu](type-PopupMenu.md). Предпочтительнее использовать этот метод, чем `get_popup().popup()`.

## Свойства

<a id="entry-55a38f6a3e6567"></a>

### `action_mode`

Тип `int` · Запись `set_action_mode` · Чтение `get_action_mode` · Переопределяет `BaseButton` · Перечисление `BaseButton.ActionMode` · По умолчанию `0`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для OptionButton.

Определяет, когда кнопка считается нажатой.

<a id="entry-c1c8c7be3ed915"></a>

### `alignment`

Тип `int` · Запись `set_text_alignment` · Чтение `get_text_alignment` · Переопределяет `Button` · Перечисление `HorizontalAlignment` · По умолчанию `0`

Свойство унаследовано от [Button](type-Button.md). Здесь приведено значение для OptionButton.

Правила выравнивания текста кнопки.

<a id="entry-49878704c3e29b"></a>

### `allow_reselect`

Тип `bool` · Запись `set_allow_reselect` · Чтение `get_allow_reselect` · По умолчанию `false`

Если `true`, текущий выбранный элемент можно выбрать снова.

<a id="entry-9b1b78bb3b658f"></a>

### `fit_to_longest_item`

Тип `bool` · Запись `set_fit_to_longest_item` · Чтение `is_fit_to_longest_item` · По умолчанию `true`

Если `true`, минимальный размер будет определяться шириной самого длинного элемента, а не текущего выбранного. Также будут учитываться поля всплывающего окна, чтобы кнопка соответствовала его общей ширине.
**Примечание:** По соображениям производительности минимальный размер не обновляется немедленно при добавлении, удалении или изменении элементов.

<a id="entry-dd0d6e68f20b91"></a>

### `item_count`

Тип `int` · Запись `set_item_count` · Чтение `get_item_count` · По умолчанию `0`

Количество элементов для выбора.

<a id="entry-ad9240c7b2313d"></a>

### `popup/item_{index}/disabled`

Тип `bool` · По умолчанию `false`

Если `true`, элемент по `index` отключен.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-3b5877360ec616"></a>

### `popup/item_{index}/icon`

Тип `Texture2D`

Значок элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-9d8383037a15b7"></a>

### `popup/item_{index}/id`

Тип `int` · По умолчанию `0`

ID Идентификатор элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. item_count - 1`.

<a id="entry-0454d1009c1f4b"></a>

### `popup/item_{index}/separator`

Тип `bool` · По умолчанию `false`

Если `true`, то элемент по адресу `index` является разделителем.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-d0566769b0b2ea"></a>

### `popup/item_{index}/text`

Тип `String` · По умолчанию `""`

Текст элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-9e854c4d56956e"></a>

### `search_bar_enabled`

Тип `bool` · Запись `set_search_bar_enabled` · Чтение `is_search_bar_enabled` · По умолчанию `false`

Если `true`, в верхней части [PopupMenu](type-PopupMenu.md) отображается строка поиска для фильтрации элементов. См. `search_bar_min_item_count` для динамического управления ее видимостью в зависимости от количества элементов.

<a id="entry-6cb93c96a1d4a0"></a>

### `search_bar_fuzzy_search_enabled`

Тип `bool` · Запись `set_search_bar_fuzzy_search_enabled` · Чтение `is_search_bar_fuzzy_search_enabled` · По умолчанию `true`

Если `true`, включается нечеткий поиск в строке поиска [PopupMenu](type-PopupMenu.md). Это позволяет включать в результаты поиска элементы, которые почти соответствуют поисковому запросу, а также элементы, которые соответствуют отдельным символам поискового запроса, но не по порядку.
Используйте `search_bar_fuzzy_search_max_misses`, чтобы установить максимальное количество несовпадений, допустимых в результатах поиска.

<a id="entry-3abe88ecdee135"></a>

### `search_bar_fuzzy_search_max_misses`

Тип `int` · Запись `set_search_bar_fuzzy_search_max_misses` · Чтение `get_search_bar_fuzzy_search_max_misses` · По умолчанию `2`

Устанавливает максимальное количество несовпадений, допустимых в каждом результате поиска, когда для поисковой строки [PopupMenu](type-PopupMenu.md) включен нечеткий поиск. Любой элемент с большим количеством несовпадений будет скрыт из результатов поиска.

<a id="entry-3762723089e154"></a>

### `search_bar_min_item_count`

Тип `int` · Запись `set_search_bar_min_item_count` · Чтение `get_search_bar_min_item_count` · По умолчанию `0`

Устанавливает минимальное количество элементов, необходимое для отображения поисковой строки [PopupMenu](type-PopupMenu.md). Для того чтобы это вступило в силу, параметр `search_bar_enabled` должен быть `true`.

<a id="entry-44be78a478a4f4"></a>

### `selected`

Тип `int` · Запись `_select_int` · Чтение `get_selected` · По умолчанию `-1`

Индекс текущего выбранного элемента или `-1` , если элемент не выбран.

<a id="entry-b3b9638efa3408"></a>

### `toggle_mode`

Тип `bool` · Запись `set_toggle_mode` · Чтение `is_toggle_mode` · Переопределяет `BaseButton` · По умолчанию `true`

Свойство унаследовано от [BaseButton](type-BaseButton.md). Здесь приведено значение для OptionButton.

Если `true`, кнопка находится в режиме переключения. Заставляет кнопку переключать состояние между нажатым и ненажатым каждый раз, когда нажимается ее область.

## Элементы темы

<a id="entry-c857c6145d7e63"></a>

### `arrow_margin`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное пространство между значком стрелки и правым краем кнопки.

<a id="entry-475a35b00a4ad7"></a>

### `modulate_arrow`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Если значение отличается от `0`, значок стрелки будет изменен в соответствии с цветом шрифта.

<a id="entry-63b74fb59f5712"></a>

### `arrow`

Категория темы `icon` · Тип `Texture2D`

Значок стрелки, который будет нарисован на правом конце кнопки.

## Сигналы

<a id="entry-988e444dc11153"></a>

### `item_focused(index: int)`

Генерируется, когда пользователь переходит к элементу, используя действия ввода `ProjectSettings.input/ui_up` или `ProjectSettings.input/ui_down`. В качестве аргумента передается индекс элемента, на котором был установлен фокус.

<a id="entry-d76601ab2617ec"></a>

### `item_selected(index: int)`

Вызывается, когда текущий элемент был изменен пользователем. Индекс выбранного элемента передается как аргумент.
`allow_reselect` должен быть включен для повторного выбора элемента.

## Дополнительные методы в дампе Windows

<a id="entry-9af7c8c778af95"></a>

### `set_search_bar_enabled(enabled: bool) → void`

[option_button.cpp, строка 398](../source/scene/f53516902cc0ae.html#f33)

Записывает значение свойства `search_bar_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3a92c3fd85c4ec"></a>

### `set_search_bar_min_item_count(count: int) → void`

[option_button.cpp, строка 406](../source/scene/f53516902cc0ae.html#f35)

Записывает значение свойства `search_bar_min_item_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f57d8b4ec8d2b6"></a>

### `get_search_bar_min_item_count() → int`

[option_button.cpp, строка 410](../source/scene/f53516902cc0ae.html#f36)

Возвращает значение свойства `search_bar_min_item_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-890d780e01bdb2"></a>

### `set_search_bar_fuzzy_search_enabled(enabled: bool) → void`

[option_button.cpp, строка 414](../source/scene/f53516902cc0ae.html#f37)

Записывает значение свойства `search_bar_fuzzy_search_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c0fda70112606"></a>

### `is_search_bar_fuzzy_search_enabled() → bool`

[option_button.cpp, строка 418](../source/scene/f53516902cc0ae.html#f38)

Возвращает значение свойства `search_bar_fuzzy_search_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1fc6b5911cdfe0"></a>

### `set_search_bar_fuzzy_search_max_misses(max_misses: int) → void`

[option_button.cpp, строка 422](../source/scene/f53516902cc0ae.html#f39)

Записывает значение свойства `search_bar_fuzzy_search_max_misses`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c41e3f25dac569"></a>

### `get_search_bar_fuzzy_search_max_misses() → int`

[option_button.cpp, строка 426](../source/scene/f53516902cc0ae.html#f40)

Возвращает значение свойства `search_bar_fuzzy_search_max_misses`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-38fb12eb2a2a40"></a>

### `is_search_bar_enabled() → bool`

[option_button.cpp, строка 402](../source/scene/f53516902cc0ae.html#f34)

Возвращает значение свойства `search_bar_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f9240f0478a6ef"></a>

### `get_selected() → int`

[option_button.cpp, строка 529](../source/scene/f53516902cc0ae.html#f49)

Возвращает значение свойства `selected`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cab243f85c2bbd"></a>

### `set_item_count(count: int) → void`

[option_button.cpp, строка 317](../source/scene/f53516902cc0ae.html#f25)

Записывает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd3dc5be0c778"></a>

### `get_item_count() → int`

[option_button.cpp, строка 373](../source/scene/f53516902cc0ae.html#f28)

Возвращает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f57722be26f3a9"></a>

### `set_fit_to_longest_item(fit: bool) → void`

[option_button.cpp, строка 377](../source/scene/f53516902cc0ae.html#f29)

Записывает значение свойства `fit_to_longest_item`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-42dfdab1f90cb0"></a>

### `is_fit_to_longest_item() → bool`

[option_button.cpp, строка 386](../source/scene/f53516902cc0ae.html#f30)

Возвращает значение свойства `fit_to_longest_item`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-bac16edae5e7e4"></a>

### `set_allow_reselect(allow: bool) → void`

[option_button.cpp, строка 390](../source/scene/f53516902cc0ae.html#f31)

Записывает значение свойства `allow_reselect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a57db6a03a94f7"></a>

### `get_allow_reselect() → bool`

[option_button.cpp, строка 394](../source/scene/f53516902cc0ae.html#f32)

Возвращает значение свойства `allow_reselect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/option_button.cpp](../source/scene/f53516902cc0ae.html)
- [scene/gui/option_button.h](../source/scene/8f6a4a185c2868.html)
