# PopupMenu

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Popup](type-Popup.md) → [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PopupMenu.xml)

Модальное окно, используемое для отображения списка опций.

[PopupMenu](type-PopupMenu.md) — это модальное окно, используемое для отображения списка параметров. Полезно для панелей инструментов и контекстных меню.
Размер [PopupMenu](type-PopupMenu.md) можно ограничить с помощью `Window.max_size`. Если высота списка элементов превышает максимальную высоту [PopupMenu](type-PopupMenu.md), [ScrollContainer](type-ScrollContainer.md) внутри всплывающего окна позволит пользователю прокручивать содержимое. Если максимальный размер не установлен или установлен на `0`, высота [PopupMenu](type-PopupMenu.md) будет ограничена родительским прямоугольником.
Все методы `set_*` допускают отрицательные индексы элементов, т.е. `-1` для доступа к последнему элементу, `-2` для выбора предпоследнего элемента и так далее.
**Инкрементальный поиск:** Как и [ItemList](type-ItemList.md) и [Tree](type-Tree.md), [PopupMenu](type-PopupMenu.md) поддерживает поиск внутри списка, пока элемент управления находится в фокусе. Нажмите клавишу, соответствующую первой букве имени элемента, чтобы выбрать первый элемент, начинающийся с заданной буквы. После этого есть два способа выполнить инкрементальный поиск: 1) Нажмите ту же клавишу еще раз до истечения времени ожидания, чтобы выбрать следующий элемент, начинающийся с той же буквы. 2) Нажмите клавиши с буквами, соответствующими остальной части слова, до истечения времени ожидания, чтобы выбрать нужный элемент напрямую. Оба действия будут сброшены до начала списка, если прошло время ожидания с момента последнего нажатия клавиши. Вы можете настроить время ожидания, изменив параметр `ProjectSettings.gui/timers/incremental_search_max_interval_msec`.
**Примечание:** [PopupMenu](type-PopupMenu.md) по умолчанию невидим. Чтобы сделать его видимым, вызовите один из методов `popup_*` из [Window](type-Window.md) на узле, например, `Window.popup_centered_clamped`.
**Примечание:** Значения ID, используемые для элементов, ограничены 32 битами, а не полными 64 битами [int](type-int.md). Диапазон значений составляет от `-2^32` до `2^32 - 1`, т.е. от `-2147483648` до `2147483647`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-bbaf2e77f49237"></a>

### `activate_item_by_event(event: InputEvent, for_global_only: bool = false) → bool`

[popup_menu.cpp, строка 3010](../source/scene/7ee2fe488be402.html#f119)

Проверяет предоставленное `event` на соответствие сочетаниям клавиш и ускорителям [PopupMenu](type-PopupMenu.md) и активирует первый элемент с соответствующими событиями. Если `for_global_only` равно `true`, будут вызваны только сочетания клавиш и ускорители с `global`, установленными на `true`.
Возвращает `true`, если элемент был успешно активирован.
**Примечание:** Некоторые [Control](type-Control.md), такие как [MenuButton](type-MenuButton.md), будут вызывать этот метод автоматически.

<a id="entry-68edb39e56328f"></a>

### `add_check_item(label: String, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1782](../source/scene/7ee2fe488be402.html#f42)

Аргумент `accel` · Перечисление `Key`

Добавляет новый отмечаемый элемент с текстом `label`.
`id` может быть указан дополнительно, а также ускоритель (`accel`). Если `id` не указан, он будет создан из индекса. Если `accel` не указан, то элементу будет назначено значение по умолчанию 0 (соответствующее `@GlobalScope.KEY_NONE`) (что означает, что у него не будет ускорителя). См. `get_item_accelerator` для получения дополнительной информации об ускорителях.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.

<a id="entry-a899d57b059819"></a>

### `add_check_shortcut(shortcut: Shortcut, id: int = -1, global: bool = false) → void`

[popup_menu.cpp, строка 1976](../source/scene/7ee2fe488be402.html#f50)

Добавляет новый отмечаемый элемент и назначает ему указанный [Shortcut](type-Shortcut.md). Устанавливает метку флажка на имя [Shortcut](type-Shortcut.md).
`id` может быть указан по желанию. Если `id` не указан, он будет создан из индекса.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.

<a id="entry-44aa0ca6b330c9"></a>

### `add_icon_check_item(texture: Texture2D, label: String, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1806](../source/scene/7ee2fe488be402.html#f43)

Аргумент `accel` · Перечисление `Key`

Добавляет новый отмечаемый элемент с текстом `label` и значком `texture`.
`id` может быть указан дополнительно, а также ускоритель (`accel`). Если `id` не указан, он будет создан из индекса. Если `accel` не указан, то элементу будет назначено значение по умолчанию 0 (соответствующее `@GlobalScope.KEY_NONE`) (что означает, что у него не будет ускорителя). См. `get_item_accelerator` для получения дополнительной информации об ускорителях.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.

<a id="entry-c59284ecf287d6"></a>

### `add_icon_check_shortcut(texture: Texture2D, shortcut: Shortcut, id: int = -1, global: bool = false) → void`

[popup_menu.cpp, строка 2006](../source/scene/7ee2fe488be402.html#f51)

Добавляет новый отмечаемый элемент и назначает ему указанный [Shortcut](type-Shortcut.md) и значок `texture`. Устанавливает метку флажка на имя [Shortcut](type-Shortcut.md).
`id` может быть указан по желанию. Если `id` не указан, он будет создан из индекса.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.

<a id="entry-b7c009470e2de6"></a>

### `add_icon_item(texture: Texture2D, label: String, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1758](../source/scene/7ee2fe488be402.html#f41)

Аргумент `accel` · Перечисление `Key`

Добавляет новый элемент с текстом `label` и значком `texture`.
`id` может быть указан дополнительно, а также ускоритель (`accel`). Если `id` не указан, он будет создан из индекса. Если `accel` не указан, то элементу будет назначено значение по умолчанию 0 (соответствующее `@GlobalScope.KEY_NONE`) (что означает, что у него не будет ускорителя). Подробнее об ускорителях см. `get_item_accelerator`.

<a id="entry-51bbc2db91c9c8"></a>

### `add_icon_radio_check_item(texture: Texture2D, label: String, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1856](../source/scene/7ee2fe488be402.html#f45)

Аргумент `accel` · Перечисление `Key`

То же, что и `add_icon_check_item`, но использует кнопку-переключатель.

<a id="entry-92e28cbf7f4dbf"></a>

### `add_icon_radio_check_shortcut(texture: Texture2D, shortcut: Shortcut, id: int = -1, global: bool = false) → void`

[popup_menu.cpp, строка 2068](../source/scene/7ee2fe488be402.html#f53)

То же, что и `add_icon_check_shortcut`, но использует кнопку-переключатель.

<a id="entry-6929dd5057c788"></a>

### `add_icon_shortcut(texture: Texture2D, shortcut: Shortcut, id: int = -1, global: bool = false, allow_echo: bool = false) → void`

[popup_menu.cpp, строка 1946](../source/scene/7ee2fe488be402.html#f49)

Добавляет новый элемент и назначает ему указанный [Shortcut](type-Shortcut.md) и значок `texture`. Устанавливает метку флажка на имя [Shortcut](type-Shortcut.md).
`id` может быть указан по желанию. Если `id` не указан, он будет создан из индекса.
Если `allow_echo` равен `true`, ярлык может быть активирован с помощью событий echo (эхо, подражатель).

<a id="entry-b65132976016cd"></a>

### `add_item(label: String, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1736](../source/scene/7ee2fe488be402.html#f40)

Аргумент `accel` · Перечисление `Key`

Добавляет новый элемент с текстом `label`.
`id` может быть указан дополнительно, а также ускоритель (`accel`). Если `id` не указан, он будет создан из индекса. Если `accel` не указан, то элементу будет назначено значение по умолчанию 0 (соответствующее `@GlobalScope.KEY_NONE`) (что означает, что у него не будет ускорителя). Подробнее об ускорителях см. `get_item_accelerator`.
**Примечание:** Указанный `id` используется только в сигналах `id_pressed` и `id_focused`. Он не связан с аргументами `index`, например, в `set_item_checked`.

<a id="entry-2b46bff0ab44fb"></a>

### `add_multistate_item(label: String, max_states: int, default_state: int = 0, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1882](../source/scene/7ee2fe488be402.html#f46)

Аргумент `accel` · Перечисление `Key`

Добавляет новый элемент с несколькими состояниями с текстом `label`.
В отличие от обычных бинарных элементов, элементы с несколькими состояниями могут иметь более двух состояний, как определено `max_states`. Значение по умолчанию определяется `default_state`.
`id` может быть предоставлен дополнительно, а также ускоритель (`accel`). Если `id` не указан, он будет создан из индекса. Если `accel` не указан, то элементу будет назначено значение по умолчанию 0 (соответствующее `@GlobalScope.KEY_NONE`) (что означает, что у него не будет ускорителя). См. `get_item_accelerator` для получения дополнительной информации об ускорителях.


```
func _ready():
	add_multistate_item("Item", 3, 0)

	index_pressed.connect(func(index: int):
			toggle_item_multistate(index)
			match get_item_multistate(index):
				0:
					print("Первое состояние")
				1:
					print("Второе состояние")
				2:
					print("Третье состояние")
		)
```


**Примечание:** Элементы с несколькими состояниями не обновляют свое состояние автоматически и это должно быть сделано вручную. См. `toggle_item_multistate`, `set_item_multistate` и `get_item_multistate` для получения дополнительной информации о том, как управлять этим.

<a id="entry-5ee6910ed2aaee"></a>

### `add_radio_check_item(label: String, id: int = -1, accel: int = 0) → void`

[popup_menu.cpp, строка 1832](../source/scene/7ee2fe488be402.html#f44)

Аргумент `accel` · Перечисление `Key`

Добавляет новую кнопку выбора радио с текстом `label`.
`id` может быть необязательно указан, а также ускоритель (`accel`). Если `id` не указан, он будет создан из индекса. Если `accel` не указан, то элементу будет назначено значение по умолчанию 0 (соответствующее `@GlobalScope.KEY_NONE`) (что означает, что у него не будет ускорителя). См. `get_item_accelerator` для получения дополнительной информации об ускорителях.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.

<a id="entry-0c48997d74961e"></a>

### `add_radio_check_shortcut(shortcut: Shortcut, id: int = -1, global: bool = false) → void`

[popup_menu.cpp, строка 2038](../source/scene/7ee2fe488be402.html#f52)

Добавляет новую кнопку-переключатель и назначает ей [Shortcut](type-Shortcut.md). Устанавливает метку флажка на имя [Shortcut](type-Shortcut.md).
Можно указать `id` по желанию. Если `id` не указан, он будет создан из индекса.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.

<a id="entry-cee810627d5bfc"></a>

### `add_separator(label: String = "", id: int = -1) → void`

[popup_menu.cpp, строка 3144](../source/scene/7ee2fe488be402.html#f124)

Добавляет разделитель между элементами. Разделители также занимают индекс, который можно задать с помощью параметра `id`.
`label` может быть дополнительно предоставлен, который будет отображаться в центре разделителя.

<a id="entry-787c1e1ac60490"></a>

### `add_shortcut(shortcut: Shortcut, id: int = -1, global: bool = false, allow_echo: bool = false) → void`

[popup_menu.cpp, строка 1918](../source/scene/7ee2fe488be402.html#f48)

Добавляет [Shortcut](type-Shortcut.md).
`id` может быть предоставлен по желанию. Если `id` не предоставлен, он будет создан из индекса.
Если `allow_echo` равен `true`, ярлык может быть активирован с помощью событий echo.

<a id="entry-cf5b6074b78cb0"></a>

### `add_submenu_item(label: String, submenu: String, id: int = -1) → void`

[popup_menu.cpp, строка 2100](../source/scene/7ee2fe488be402.html#f54)

Добавляет элемент, который будет действовать как подменю родительского узла [PopupMenu](type-PopupMenu.md) при щелчке. Аргумент `submenu` должен быть именем существующего [PopupMenu](type-PopupMenu.md), который был добавлен как дочерний к этому узлу. Это подменю будет показано при щелчке элемента, наведении на него достаточно долго или активации с помощью действий ввода `ui_select` или `ui_right`.
`id` может быть необязательно указан. Если `id` не указан, он будет создан из индекса.

**deprecated** Вместо этого предпочтительнее использовать `add_submenu_node_item`.

<a id="entry-5bb04bebbb0154"></a>

### `add_submenu_node_item(label: String, submenu: PopupMenu, id: int = -1) → void`

[popup_menu.cpp, строка 2107](../source/scene/7ee2fe488be402.html#f55)

Добавляет элемент, который будет действовать как подменю родительского узла [PopupMenu](type-PopupMenu.md) при щелчке. Это подменю будет показано, когда элемент щелкают, наводят достаточно долго или активируют с помощью действий ввода `ui_select` или `ui_right`.
`submenu` должен быть либо дочерним элементом этого [PopupMenu](type-PopupMenu.md), либо не иметь родительского узла (в этом случае он будет автоматически добавлен как дочерний элемент). Если у всплывающего окна `submenu` есть другой родитель, этот метод не сработает.
При необходимости можно указать `id`. Если `id` не указан, он будет создан из индекса.

<a id="entry-c193cf86552b4f"></a>

### `clear(free_submenus: bool = false) → void`

[popup_menu.cpp, строка 3163](../source/scene/7ee2fe488be402.html#f125)

Удаляет все элементы из [PopupMenu](type-PopupMenu.md). Если `free_submenus` равен `true`, узлы подменю автоматически освобождаются.

<a id="entry-423a72dbcb7827"></a>

### `get_focused_item() → int`

[popup_menu.cpp, строка 2923](../source/scene/7ee2fe488be402.html#f112)

Модификаторы `const`

Возвращает индекс текущего сфокусированного элемента. Возвращает `-1`, если ни один элемент не сфокусирован.

<a id="entry-7a7e87070e87fa"></a>

### `get_item_accelerator(index: int) → int`

[popup_menu.cpp, строка 2535](../source/scene/7ee2fe488be402.html#f82)

Модификаторы `const`

Перечисление результата `Key`

Возвращает акселератор элемента по указанному `index`. Акселератор (ускоритель) — это сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. Возвращаемое значение — целое число, которое обычно является комбинацией `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`). Если для указанного `index` акселератор не определен, `get_item_accelerator` возвращает `0` (соответствует `@GlobalScope.KEY_NONE`).

<a id="entry-7fba568ccb2e10"></a>

### `get_item_auto_translate_mode(index: int) → int`

[popup_menu.cpp, строка 2505](../source/scene/7ee2fe488be402.html#f77)

Модификаторы `const`

Перечисление результата `Node.AutoTranslateMode`

Возвращает режим автоматического перевода элемента по указанному `index`.

<a id="entry-1ce29b4520bee6"></a>

### `get_item_icon(index: int) → Texture2D`

[popup_menu.cpp, строка 2520](../source/scene/7ee2fe488be402.html#f79)

Модификаторы `const`

Возвращает значок элемента по указанному `index`.

<a id="entry-9a9cef6fb181ff"></a>

### `get_item_icon_max_width(index: int) → int`

[popup_menu.cpp, строка 2525](../source/scene/7ee2fe488be402.html#f80)

Модификаторы `const`

Возвращает максимально допустимую ширину значка для элемента по указанному `index`.

<a id="entry-547585b7e1d4cf"></a>

### `get_item_icon_modulate(index: int) → Color`

[popup_menu.cpp, строка 2530](../source/scene/7ee2fe488be402.html#f81)

Модификаторы `const`

Возвращает [Color](type-Color.md), модулирующий значок элемента по указанному `index`.

<a id="entry-6bc65c00fe2dfb"></a>

### `get_item_id(index: int) → int`

[popup_menu.cpp, строка 2555](../source/scene/7ee2fe488be402.html#f86)

Модификаторы `const`

Возвращает ID идентификатор элемента по заданному `index`.

<a id="entry-ed927f3a0c153c"></a>

### `get_item_indent(index: int) → int`

[popup_menu.cpp, строка 2590](../source/scene/7ee2fe488be402.html#f92)

Модификаторы `const`

Возвращает горизонтальное смещение элемента по указанному `index`.

<a id="entry-cf892d68155b99"></a>

### `get_item_index(id: int) → int`

[popup_menu.cpp, строка 2560](../source/scene/7ee2fe488be402.html#f87)

Модификаторы `const`

Возвращает индекс элемента, содержащего указанный `id`. Индекс автоматически присваивается каждому элементу движком при добавлении и определяет порядок отображения элементов.

<a id="entry-63685a351aca37"></a>

### `get_item_language(index: int) → String`

[popup_menu.cpp, строка 2500](../source/scene/7ee2fe488be402.html#f76)

Модификаторы `const`

Возвращает код языка текста элемента.

<a id="entry-9f1ce2dfa46171"></a>

### `get_item_metadata(index: int) → Variant`

[popup_menu.cpp, строка 2540](../source/scene/7ee2fe488be402.html#f83)

Модификаторы `const`

Возвращает метаданные указанного элемента, которые могут быть любого типа. Вы можете задать их с помощью `set_item_metadata`, который обеспечивает простой способ назначения контекстных данных элементам.

<a id="entry-f6acb78722b391"></a>

### `get_item_multistate(index: int) → int`

Модификаторы `const`

Возвращает состояние элемента по указанному `index`.

<a id="entry-d39c11f7cca88b"></a>

### `get_item_multistate_max(index: int) → int`

Модификаторы `const`

Возвращает максимальные состояния элемента по указанному `index`.

<a id="entry-60f537ae1a83a0"></a>

### `get_item_shortcut(index: int) → Shortcut`

[popup_menu.cpp, строка 2585](../source/scene/7ee2fe488be402.html#f91)

Модификаторы `const`

Возвращает [Shortcut](type-Shortcut.md), связанный с элементом по указанному `index`.

<a id="entry-5e2647caac55ac"></a>

### `get_item_submenu(index: int) → String`

[popup_menu.cpp, строка 2570](../source/scene/7ee2fe488be402.html#f88)

Модификаторы `const`

Возвращает имя подменю элемента по указанному `index`. См. `add_submenu_item` для получения дополнительной информации о том, как добавить подменю.

**deprecated** Вместо этого предпочтительнее использовать `get_item_submenu_node`.

<a id="entry-962e1c7986f25f"></a>

### `get_item_submenu_node(index: int) → PopupMenu`

[popup_menu.cpp, строка 2575](../source/scene/7ee2fe488be402.html#f89)

Модификаторы `const`

Возвращает подменю элемента по указанному `index` или `null`, если подменю не было добавлено. См. `add_submenu_node_item` для получения дополнительной информации о том, как добавить подменю.

<a id="entry-529b2fb8d5fe6b"></a>

### `get_item_text(index: int) → String`

[popup_menu.cpp, строка 2485](../source/scene/7ee2fe488be402.html#f73)

Модификаторы `const`

Возвращает текст элемента по указанному `index`.

<a id="entry-160c86f350a136"></a>

### `get_item_text_direction(index: int) → int`

[popup_menu.cpp, строка 2495](../source/scene/7ee2fe488be402.html#f75)

Модификаторы `const`

Перечисление результата `Control.TextDirection`

Возвращает базовое направление написания текста элемента.

<a id="entry-34e45f70182290"></a>

### `get_item_tooltip(index: int) → String`

[popup_menu.cpp, строка 2580](../source/scene/7ee2fe488be402.html#f90)

Модификаторы `const`

Возвращает подсказку, связанную с элементом по указанному `index`.

<a id="entry-60431a72776cef"></a>

### `is_item_checkable(index: int) → bool`

[popup_menu.cpp, строка 2885](../source/scene/7ee2fe488be402.html#f107)

Модификаторы `const`

Возвращает `true`, если элемент с указанным `index` можно отметить каким-либо образом, например, если у него есть флажок или переключатель.
**Примечание:** Отмечаемые элементы просто отображают галочку или переключатель, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную.

<a id="entry-8e09a2d42b799c"></a>

### `is_item_checked(index: int) → bool`

[popup_menu.cpp, строка 2550](../source/scene/7ee2fe488be402.html#f85)

Модификаторы `const`

Возвращает `true`, если элемент с указанным `index` отмечен.

<a id="entry-859dd6c4584a61"></a>

### `is_item_disabled(index: int) → bool`

[popup_menu.cpp, строка 2545](../source/scene/7ee2fe488be402.html#f84)

Модификаторы `const`

Возвращает `true`, если элемент с указанным `index` отключен. Когда он отключен, его нельзя выбрать или вызвать его действие.
См. `set_item_disabled` для получения дополнительной информации о том, как отключить элемент.

<a id="entry-6ef66b88fad2e6"></a>

### `is_item_radio_checkable(index: int) → bool`

[popup_menu.cpp, строка 2890](../source/scene/7ee2fe488be402.html#f108)

Модификаторы `const`

Возвращает `true`, если элемент с указанным `index` имеет возможность отмечать в стиле радиокнопки.
**Примечание:** Это чисто косметическое действие; необходимо добавить логику для отметки/снятия отметки элементов в радио-группах.

<a id="entry-d300e59e1b0011"></a>

### `is_item_separator(index: int) → bool`

[popup_menu.cpp, строка 2622](../source/scene/7ee2fe488be402.html#f96)

Модификаторы `const`

Возвращает `true`, если элемент является разделителем. Если это так, он будет отображен в виде линии. См. `add_separator` для получения дополнительной информации о том, как добавить разделитель.

<a id="entry-9793790ac87901"></a>

### `is_item_shortcut_disabled(index: int) → bool`

[popup_menu.cpp, строка 2900](../source/scene/7ee2fe488be402.html#f110)

Модификаторы `const`

Возвращает `true`, если ярлык указанного элемента отключен.

<a id="entry-8148ebeabce9fd"></a>

### `is_native_menu() → bool`

[popup_menu.cpp, строка 3000](../source/scene/7ee2fe488be402.html#f118)

Модификаторы `const`

Возвращает `true`, если системное собственное меню поддерживается и в данный момент используется этим [PopupMenu](type-PopupMenu.md).

<a id="entry-190136f594d3f6"></a>

### `is_system_menu() → bool`

[popup_menu.cpp, строка 188](../source/scene/7ee2fe488be402.html#f5)

Модификаторы `const`

Возвращает `true`, если меню привязано к специальному системному меню.

<a id="entry-98eafe880e759a"></a>

### `remove_item(index: int) → void`

[popup_menu.cpp, строка 3122](../source/scene/7ee2fe488be402.html#f123)

Удаляет элемент с указанным `index` из меню.
**Примечание:** Индексы элементов после удаленного элемента будут смещены на единицу.

<a id="entry-3d6acceaaf71cc"></a>

### `scroll_to_item(index: int) → void`

[popup_menu.cpp, строка 2969](../source/scene/7ee2fe488be402.html#f115)

Перемещает вид прокрутки, делая видимым элемент с указанным `index`.

<a id="entry-fe367c3036bca8"></a>

### `set_focused_item(index: int) → void`

[popup_menu.cpp, строка 2905](../source/scene/7ee2fe488be402.html#f111)

Устанавливает текущий сфокусированный элемент как заданный `index`.
Передача `-1` в качестве индекса делает так, что ни один элемент не будет сфокусирован.

<a id="entry-b9cd1a329b7ad8"></a>

### `set_item_accelerator(index: int, accel: int) → void`

[popup_menu.cpp, строка 2315](../source/scene/7ee2fe488be402.html#f65)

Аргумент `accel` · Перечисление `Key`

Устанавливает акселератор элемента по указанному `index`. Акселератор (ускоритель) — это сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accel` — это, как правило, комбинация `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например, `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).

<a id="entry-0085d2b35dc119"></a>

### `set_item_as_checkable(index: int, enable: bool) → void`

[popup_menu.cpp, строка 2627](../source/scene/7ee2fe488be402.html#f97)

Устанавливает, есть ли у элемента с указанным `index` флажок. Если `false`, задает тип элемента как обычный текст.
**Примечание:** Отмечаемые элементы просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную.

<a id="entry-6638fe5d7e8808"></a>

### `set_item_as_radio_checkable(index: int, enable: bool) → void`

[popup_menu.cpp, строка 2650](../source/scene/7ee2fe488be402.html#f98)

Устанавливает тип элемента в указанном `index` на радиокнопку. Если `false`, тип элемента устанавливается в виде обычного текста.

<a id="entry-c8f9952eccf7a2"></a>

### `set_item_as_separator(index: int, enable: bool) → void`

[popup_menu.cpp, строка 2605](../source/scene/7ee2fe488be402.html#f95)

Отметить элемент с указанным `index` как разделитель, что означает, что он будет отображаться как строка. Если `false`, устанавливается тип элемента в виде обычного текста.

<a id="entry-0d5ba7cb0d7899"></a>

### `set_item_auto_translate_mode(index: int, mode: int) → void`

[popup_menu.cpp, строка 2207](../source/scene/7ee2fe488be402.html#f59)

Аргумент `mode` · Перечисление `Node.AutoTranslateMode`

Устанавливает режим автоматического перевода элемента по указанному `index`.
Элементы используют `Node.AUTO_TRANSLATE_MODE_INHERIT` по умолчанию, которая использует тот же режим автоматического перевода, что и само [PopupMenu](type-PopupMenu.md).

<a id="entry-fd5535fd23dcd7"></a>

### `set_item_checked(index: int, checked: bool) → void`

[popup_menu.cpp, строка 2273](../source/scene/7ee2fe488be402.html#f63)

Устанавливает состояние проверки элемента по указанному `index`.

<a id="entry-032a051fc147cf"></a>

### `set_item_disabled(index: int, disabled: bool) → void`

[popup_menu.cpp, строка 2354](../source/scene/7ee2fe488be402.html#f67)

Включает/отключает элемент с указанным `index`. Когда он отключен, его нельзя выбрать и его действие нельзя вызвать.

<a id="entry-14bccdcbacf24c"></a>

### `set_item_icon(index: int, icon: Texture2D) → void`

[popup_menu.cpp, строка 2221](../source/scene/7ee2fe488be402.html#f60)

Заменяет значок [Texture2D](type-Texture2D.md) элемента с указанным `index`.

<a id="entry-9c3d9375c8a012"></a>

### `set_item_icon_max_width(index: int, width: int) → void`

[popup_menu.cpp, строка 2242](../source/scene/7ee2fe488be402.html#f61)

Устанавливает максимально допустимую ширину значка для элемента с указанным `index`. Это ограничение применяется поверх размера значка по умолчанию и поверх `icon_max_width`. Высота регулируется в соответствии с соотношением сторон значка.

<a id="entry-133a33c325484d"></a>

### `set_item_icon_modulate(index: int, modulate: Color) → void`

[popup_menu.cpp, строка 2259](../source/scene/7ee2fe488be402.html#f62)

Устанавливает модулирующий цвет [Color](type-Color.md) значка элемента по указанному `index`.

<a id="entry-55cbc8e811c73f"></a>

### `set_item_id(index: int, id: int) → void`

[popup_menu.cpp, строка 2296](../source/scene/7ee2fe488be402.html#f64)

Устанавливает `id` элемента по указанному `index`. 
`id` используется в сигналах `id_pressed` и `id_focused`.

<a id="entry-8ca06aa5777b7e"></a>

### `set_item_indent(index: int, indent: int) → void`

[popup_menu.cpp, строка 2739](../source/scene/7ee2fe488be402.html#f101)

Устанавливает горизонтальное смещение элемента по указанному `index`.

<a id="entry-deadb39aac5105"></a>

### `set_item_index(index: int, target_index: int) → void`

[popup_menu.cpp, строка 2831](../source/scene/7ee2fe488be402.html#f105)

Изменяет индекс элемента по индексу `index` на индекс `target_index`. Это можно использовать для перемещения элемента выше других элементов. Перемещенный элемент сохранит тот же ID, даже если он был сгенерирован из исходного индекса.
**Примечание:** Индексы любых элементов между индексом `index` и индексом `target_index` будут сдвинуты на единицу.

<a id="entry-4689d3c8792696"></a>

### `set_item_language(index: int, language: String) → void`

[popup_menu.cpp, строка 2191](../source/scene/7ee2fe488be402.html#f58)

Устанавливает языковой код текста для элемента по заданному индексу равным `language`. Это используется для алгоритмов переноса строк и формирования текста. Если `language` пусто, используется текущая локаль.

<a id="entry-8ad2ca3950fa70"></a>

### `set_item_metadata(index: int, metadata: Variant) → void`

[popup_menu.cpp, строка 2339](../source/scene/7ee2fe488be402.html#f66)

Устанавливает метаданные элемента, которые могут быть любого типа. Позже вы можете получить их с помощью `get_item_metadata`, который обеспечивает простой способ назначения контекстных данных элементам.

<a id="entry-e848649b87c7de"></a>

### `set_item_multistate(index: int, state: int) → void`

[popup_menu.cpp, строка 2779](../source/scene/7ee2fe488be402.html#f103)

Устанавливает состояние элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.

<a id="entry-7178e32cc10c78"></a>

### `set_item_multistate_max(index: int, max_states: int) → void`

Устанавливает максимальные состояния элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.

<a id="entry-9c6b1870ba802f"></a>

### `set_item_shortcut(index: int, shortcut: Shortcut, global: bool = false) → void`

[popup_menu.cpp, строка 2695](../source/scene/7ee2fe488be402.html#f100)

Устанавливает [Shortcut](type-Shortcut.md) для элемента с указанным `index`.

<a id="entry-01adbab42aeca0"></a>

### `set_item_shortcut_disabled(index: int, disabled: bool) → void`

[popup_menu.cpp, строка 2801](../source/scene/7ee2fe488be402.html#f104)

Отключает [Shortcut](type-Shortcut.md) элемента с указанным `index`.

<a id="entry-257230d1d1efb3"></a>

### `set_item_submenu(index: int, submenu: String) → void`

[popup_menu.cpp, строка 2377](../source/scene/7ee2fe488be402.html#f68)

Устанавливает подменю элемента с указанным `index`. Подменю — это имя дочернего узла [PopupMenu](type-PopupMenu.md), который будет показан при щелчке по элементу.

**deprecated** Вместо этого предпочтительнее использовать `set_item_submenu_node`.

<a id="entry-c30ce2eb26c627"></a>

### `set_item_submenu_node(index: int, submenu: PopupMenu) → void`

[popup_menu.cpp, строка 2393](../source/scene/7ee2fe488be402.html#f69)

Устанавливает подменю элемента с указанным `index`. Подменю — это узел [PopupMenu](type-PopupMenu.md), который будет показан при щелчке по элементу. Он должен быть либо дочерним элементом этого [PopupMenu](type-PopupMenu.md), либо не иметь родителя (в этом случае он будет автоматически добавлен как дочерний элемент). Если у всплывающего элемента `submenu` есть другой родитель, этот метод завершится ошибкой.

<a id="entry-ffca3286ed12ed"></a>

### `set_item_text(index: int, text: String) → void`

[popup_menu.cpp, строка 2148](../source/scene/7ee2fe488be402.html#f56)

Устанавливает текст элемента по указанному `index`.

<a id="entry-7d2c2995518049"></a>

### `set_item_text_direction(index: int, direction: int) → void`

[popup_menu.cpp, строка 2173](../source/scene/7ee2fe488be402.html#f57)

Аргумент `direction` · Перечисление `Control.TextDirection`

Устанавливает базовое направление написания текста элемента.

<a id="entry-a513a9a9e498ec"></a>

### `set_item_tooltip(index: int, tooltip: String) → void`

[popup_menu.cpp, строка 2673](../source/scene/7ee2fe488be402.html#f99)

Устанавливает подсказку [String](type-String.md) для элемента с указанным `index`.

<a id="entry-caf35ed999cdf6"></a>

### `toggle_item_checked(index: int) → void`

[popup_menu.cpp, строка 2470](../source/scene/7ee2fe488be402.html#f72)

Переключает состояние проверки элемента по указанному `index`.

<a id="entry-49dac3259a1403"></a>

### `toggle_item_multistate(index: int) → void`

[popup_menu.cpp, строка 2864](../source/scene/7ee2fe488be402.html#f106)

Перейти к следующему состоянию элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.

## Свойства

<a id="entry-127a8e9f01bef7"></a>

### `allow_search`

Тип `bool` · Запись `set_allow_search` · Чтение `get_allow_search` · По умолчанию `true`

Если `true`, позволяет осуществлять навигацию по [PopupMenu](type-PopupMenu.md) с помощью буквенных клавиш.

<a id="entry-17784d30d367f6"></a>

### `canvas_item_default_texture_filter`

Тип `int` · Запись `set_default_canvas_item_texture_filter` · Чтение `get_default_canvas_item_texture_filter` · Переопределяет `Viewport` · Перечисление `Viewport.DefaultCanvasItemTextureFilter` · По умолчанию `4`

Свойство унаследовано от [Viewport](type-Viewport.md). Здесь приведено значение для PopupMenu.

Режим фильтрации по умолчанию, используемый узлами [CanvasItem](type-CanvasItem.md) в этом окне просмотра.

<a id="entry-6844791f741f72"></a>

### `canvas_item_default_texture_repeat`

Тип `int` · Запись `set_default_canvas_item_texture_repeat` · Чтение `get_default_canvas_item_texture_repeat` · Переопределяет `Viewport` · Перечисление `Viewport.DefaultCanvasItemTextureRepeat` · По умолчанию `3`

Свойство унаследовано от [Viewport](type-Viewport.md). Здесь приведено значение для PopupMenu.

Режим повтора по умолчанию, используемый узлами [CanvasItem](type-CanvasItem.md) в этом окне просмотра.

<a id="entry-d23df14a6ddc98"></a>

### `hide_on_checkable_item_selection`

Тип `bool` · Запись `set_hide_on_checkable_item_selection` · Чтение `is_hide_on_checkable_item_selection` · По умолчанию `true`

Если `true`, скрывает [PopupMenu](type-PopupMenu.md) при выборе флажка или переключателя.

<a id="entry-a2d17360d6754d"></a>

### `hide_on_item_selection`

Тип `bool` · Запись `set_hide_on_item_selection` · Чтение `is_hide_on_item_selection` · По умолчанию `true`

Если `true`, скрывает [PopupMenu](type-PopupMenu.md) при выборе элемента.

<a id="entry-d170a3c8787f22"></a>

### `hide_on_state_item_selection`

Тип `bool` · Запись `set_hide_on_state_item_selection` · Чтение `is_hide_on_state_item_selection` · По умолчанию `false`

Если `true`, скрывает [PopupMenu](type-PopupMenu.md) при выборе элемента состояния.

<a id="entry-dd0d6e68f20b91"></a>

### `item_count`

Тип `int` · Запись `set_item_count` · Чтение `get_item_count` · По умолчанию `0`

Количество элементов в списке на данный момент.

<a id="entry-46b4dbbba99b99"></a>

### `item_{index}/checkable`

Тип `int` · По умолчанию `0`

Тип элемента, который можно проверить (Включить/Выключить), находится по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-405844424d9657"></a>

### `item_{index}/checked`

Тип `bool` · По умолчанию `false`

Если `true`, включается/выключается элемент по `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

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

<a id="entry-c2fa48664b447f"></a>

### `item_{index}/id`

Тип `int` · По умолчанию `0`

ID Идентификатор элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. item_count - 1`.

<a id="entry-02f1ef9b0ca74c"></a>

### `item_{index}/separator`

Тип `bool` · По умолчанию `false`

Если `true`, то элемент по адресу `index` является разделителем.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-4b547d107158de"></a>

### `item_{index}/text`

Тип `String` · По умолчанию `""`

Текст элемента по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. item_count - 1`.

<a id="entry-2929fdd5fb9837"></a>

### `prefer_native_menu`

Тип `bool` · Запись `set_prefer_native_menu` · Чтение `is_prefer_native_menu` · По умолчанию `false`

Если `true`, [MenuBar](type-MenuBar.md) будет использовать собственное меню, если поддерживается.
**Примечание:** Если [PopupMenu](type-PopupMenu.md) связан с [StatusIndicator](type-StatusIndicator.md), [MenuBar](type-MenuBar.md) или другим элементом [PopupMenu](type-PopupMenu.md), он может использовать собственное меню независимо от этого свойства, используйте `is_native_menu`, чтобы проверить это.

<a id="entry-9e854c4d56956e"></a>

### `search_bar_enabled`

Тип `bool` · Запись `set_search_bar_enabled` · Чтение `is_search_bar_enabled` · По умолчанию `false`

Если `true`, в верхней части [PopupMenu](type-PopupMenu.md) отображается строка поиска для фильтрации элементов. См. `search_bar_min_item_count` для динамического управления ее видимостью в зависимости от количества элементов.
**Примечание:** При включении `allow_search` игнорируется.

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

Устанавливает минимальное количество элементов, необходимое для отображения строки поиска. Для того чтобы это имело какой-либо эффект, параметр `search_bar_enabled` должен быть `true`. Элементы-разделители не учитываются.

<a id="entry-4c2e0b07a151d0"></a>

### `shrink_height`

Тип `bool` · Запись `set_shrink_height` · Чтение `get_shrink_height` · По умолчанию `true`

Если `true`, то при отображении [PopupMenu](type-PopupMenu.md) оно уменьшается до минимальной высоты.

<a id="entry-5751397e946cb6"></a>

### `shrink_width`

Тип `bool` · Запись `set_shrink_width` · Чтение `get_shrink_width` · По умолчанию `true`

Если `true`, то при отображении [PopupMenu](type-PopupMenu.md) оно уменьшается до минимальной ширины.

<a id="entry-1c29f5530a0aaf"></a>

### `submenu_popup_delay`

Тип `float` · Запись `set_submenu_popup_delay` · Чтение `get_submenu_popup_delay` · По умолчанию `0.2`

Устанавливает время задержки в секундах для всплывающего окна подменю при наведении курсора мыши. Если всплывающее меню добавлено как дочерний элемент другого (действующее как подменю), оно унаследует время задержки родительского пункта меню.
**Примечание:** Если курсор мыши выходит из пункта подменю с открытым подменю и переходит в другой пункт подменю, время задержки всплывающего окна подменю зависит от направления движения курсора мыши к открытому подменю. Если курсор мыши движется к подменю, открытое подменю будет ждать приблизительно `0.5` секунды, прежде чем закрыться, что позволит открыться находящемуся подменю. Эта дополнительная задержка дает курсору время переместиться к открытому подменю, не закрывая его преждевременно. Если курсор мыши не движется к открытому подменю, например, вниз, открытое подменю закроется немедленно.

<a id="entry-daf0827156b19f"></a>

### `system_menu_id`

Тип `int` · Запись `set_system_menu` · Чтение `get_system_menu` · Перечисление `NativeMenu.SystemMenus` · По умолчанию `0`

Если установлено одно из значений `NativeMenu.SystemMenus`, это [PopupMenu](type-PopupMenu.md) привязано к специальному системному меню. Только одно [PopupMenu](type-PopupMenu.md) может быть привязано к каждому специальному меню одновременно.

<a id="entry-2c4ac7cf3de367"></a>

### `transparent`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для PopupMenu.

Если `true`, фон [Window](type-Window.md) может быть прозрачным. Лучше всего использовать это со встроенными окнами.
**Примечание:** Поддержка прозрачности реализована в Linux, macOS и Windows, но доступность может зависеть от драйвера графического процессора, диспетчера отображения и возможностей композитора.
**Примечание:** Это свойство не имеет эффекта, если `ProjectSettings.display/window/per_pixel_transparency/allowed` установлено в `false`.

<a id="entry-e9be177b2c655f"></a>

### `transparent_bg`

Тип `bool` · Запись `set_transparent_background` · Чтение `has_transparent_background` · Переопределяет `Viewport` · По умолчанию `true`

Свойство унаследовано от [Viewport](type-Viewport.md). Здесь приведено значение для PopupMenu.

Если `true`, то фон окна просмотра должен быть прозрачным.
**Примечание:** Из-за технических ограничений некоторые функции рендеринга отключаются, когда окно просмотра имеет прозрачный фон. В настоящее время это относится к отражениям в экранном пространстве, рассеиванию под поверхностью и глубине резкости (DOF).

## Элементы темы

<a id="entry-d72f4a4b58f252"></a>

### `font_accelerator_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.7, 0.7, 0.7, 0.8)`

Текст [Color](type-Color.md), используемый для ярлыков и ускорителей, которые отображаются рядом с именем пункта меню при определении. См. `get_item_accelerator` для получения дополнительной информации об ускорителях (accelerators).

<a id="entry-2b4a4a5cd8ae23"></a>

### `font_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

Текст по умолчанию [Color](type-Color.md) для названий пунктов меню.

<a id="entry-376ca23ecf43dc"></a>

### `font_disabled_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.4, 0.4, 0.4, 0.8)`

[Color](type-Color.md) используется для текста, в отключенных пунктах меню.

<a id="entry-a59f2d3a0f8fa1"></a>

### `font_hover_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) используется для наведенного текста.

<a id="entry-7626b430a7da97"></a>

### `font_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста пункта меню.

<a id="entry-7912f5e52fca51"></a>

### `font_separator_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0.875, 0.875, 0.875, 1)`

[Color](type-Color.md) используется для текста маркированных разделителей. См. `add_separator`.

<a id="entry-30556d30fb52a8"></a>

### `font_separator_outline_color`

Категория темы `color` · Тип `Color` · По умолчанию `Color(0, 0, 0, 1)`

Оттенок контура текста маркированного разделителя.

<a id="entry-401e82ce7c7368"></a>

### `gutter_compact`

Категория темы `constant` · Тип `int` · По умолчанию `1`

Если значение не равно `0`, то, по возможности, область с иконками будет объединена с областью с флажками. Это логическое значение.

<a id="entry-47216ba98442fd"></a>

### `h_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Горизонтальное пространство между элементами.

<a id="entry-d1083dd6a8371f"></a>

### `icon_max_width`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Максимально допустимая ширина значка элемента. Это ограничение применяется поверх размера значка по умолчанию, но до значения, установленного с помощью `set_item_icon_max_width`. Высота регулируется в соответствии с соотношением значка.

<a id="entry-09bc3944e9e091"></a>

### `indent`

Категория темы `constant` · Тип `int` · По умолчанию `10`

Ширина одного уровня отступа.

<a id="entry-bb55a2f9b8f97d"></a>

### `item_end_padding`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Горизонтальный отступ справа от элементов (или слева в макете с написанием справа налево).

<a id="entry-0acaa737744020"></a>

### `item_start_padding`

Категория темы `constant` · Тип `int` · По умолчанию `2`

Горизонтальный отступ слева от элементов (или справа в макете с написанием справа налево).

<a id="entry-3ef5ee29fafa47"></a>

### `outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста элемента.
**Примечание:** При использовании шрифта с включенным `FontFile.multichannel_signed_distance_field` его `FontFile.msdf_pixel_range` должен быть установлен как минимум в *дважды* раза больше значения `outline_size`, чтобы контур выглядел правильно. В противном случае контур может оказаться обрезанным раньше, чем предполагалось.

<a id="entry-5d0d6e8892496c"></a>

### `search_bar_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальное расстояние между строкой поиска и пунктами меню.

<a id="entry-f6105f8cf52b05"></a>

### `separator_outline_size`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Размер контура текста маркированного разделителя.

<a id="entry-efe3066e49da22"></a>

### `v_separation`

Категория темы `constant` · Тип `int` · По умолчанию `4`

Вертикальное расстояние между каждым пунктом меню.

<a id="entry-2acbc27559c66f"></a>

### `font`

Категория темы `font` · Тип `Font`

[Font](type-Font.md) используемый для пунктов меню.

<a id="entry-9a1fd19d97ae33"></a>

### `font_separator`

Категория темы `font` · Тип `Font`

[Font](type-Font.md), используемый для маркированного разделителя.

<a id="entry-375a3a5791751e"></a>

### `font_separator_size`

Категория темы `font_size` · Тип `int`

Размер шрифта маркированного разделителя.

<a id="entry-7e868d7856e136"></a>

### `font_size`

Категория темы `font_size` · Тип `int`

Размер шрифта пунктов меню.

<a id="entry-be9ac534b115c9"></a>

### `checked`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для отмеченных флажками элементов.

<a id="entry-9de105980e8c7a"></a>

### `checked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для отмеченных флажками элементов, когда они отключены.

<a id="entry-96029b98f6e525"></a>

### `radio_checked`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для отмеченных элементов переключателя.

<a id="entry-1c991e72a10cc7"></a>

### `radio_checked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для отмеченных элементов переключателя, когда они отключены.

<a id="entry-be3c2aa27b268f"></a>

### `radio_unchecked`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для неотмеченных элементов переключателя.

<a id="entry-6707160cd0f8e5"></a>

### `radio_unchecked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для неотмеченных элементов переключателя, когда они отключены.

<a id="entry-d39d6c395d2632"></a>

### `search`

Категория темы `icon` · Тип `Texture2D`

[Texture2D](type-Texture2D.md) иконка для значка поиска в строке поиска.

<a id="entry-c111ba922b2c1c"></a>

### `submenu`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для стрелки подменю (для макетов слева направо).

<a id="entry-664e02805e9f67"></a>

### `submenu_mirrored`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для стрелки подменю (для макетов справа налево).

<a id="entry-ec5a6b9bd25655"></a>

### `unchecked`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для неотмеченных флажков.

<a id="entry-5d187bc851faa0"></a>

### `unchecked_disabled`

Категория темы `icon` · Тип `Texture2D`

Значок [Texture2D](type-Texture2D.md) для неотмеченных элементов флажка, когда они отключены.

<a id="entry-dc943f7427520e"></a>

### `hover`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) отображается при наведении курсора на элемент [PopupMenu](type-PopupMenu.md).

<a id="entry-27c88f511e1f82"></a>

### `labeled_separator_left`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для левой стороны маркированного разделителя. См. `add_separator`.

<a id="entry-bf5641e5d2c661"></a>

### `labeled_separator_right`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для правой стороны маркированного разделителя. См. `add_separator`.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) для фоновой панели.

<a id="entry-239e7dee2634a5"></a>

### `separator`

Категория темы `style` · Тип `StyleBox`

[StyleBox](type-StyleBox.md) используется для разделителей. См. `add_separator`.

## Сигналы

<a id="entry-a5b6d9b4c668f0"></a>

### `id_focused(id: int)`

Вызывается, когда пользователь перешел к элементу с некоторым `id` с помощью действия ввода `ProjectSettings.input/ui_up` или `ProjectSettings.input/ui_down`.

<a id="entry-8e88b677787497"></a>

### `id_pressed(id: int)`

Вызывается при нажатии на элемент с определенным `id`. Также генерируется при активации его акселератора в macOS.
**Примечание:** Если `id` отрицательное (либо явно, либо из-за переполнения), будет возвращен соответствующий индекс.

<a id="entry-44091d4e83e49d"></a>

### `index_pressed(index: int)`

Вызывается при нажатии на элемент с индексом `index`. Также генерируется при активации соответствующей комбинации клавиш в macOS.

<a id="entry-da2b2f905954b5"></a>

### `menu_changed()`

Генерируется при добавлении, изменении или удалении любого элемента.

## Дополнительные методы в дампе Windows

<a id="entry-21b1a40f3d45fc"></a>

### `set_prefer_native_menu(enabled: bool) → void`

[popup_menu.cpp, строка 2985](../source/scene/7ee2fe488be402.html#f116)

Записывает значение свойства `prefer_native_menu`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e626b47c52a23f"></a>

### `is_prefer_native_menu() → bool`

[popup_menu.cpp, строка 2996](../source/scene/7ee2fe488be402.html#f117)

Возвращает значение свойства `prefer_native_menu`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-cab243f85c2bbd"></a>

### `set_item_count(count: int) → void`

[popup_menu.cpp, строка 2927](../source/scene/7ee2fe488be402.html#f113)

Записывает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd3dc5be0c778"></a>

### `get_item_count() → int`

[popup_menu.cpp, строка 2965](../source/scene/7ee2fe488be402.html#f114)

Возвращает значение свойства `item_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f386ccffcbe1d9"></a>

### `set_hide_on_item_selection(enable: bool) → void`

[popup_menu.cpp, строка 3246](../source/scene/7ee2fe488be402.html#f129)

Записывает значение свойства `hide_on_item_selection`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-02e5bdb52a5713"></a>

### `is_hide_on_item_selection() → bool`

[popup_menu.cpp, строка 3250](../source/scene/7ee2fe488be402.html#f130)

Возвращает значение свойства `hide_on_item_selection`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5a03fccf74d291"></a>

### `set_hide_on_checkable_item_selection(enable: bool) → void`

[popup_menu.cpp, строка 3254](../source/scene/7ee2fe488be402.html#f131)

Записывает значение свойства `hide_on_checkable_item_selection`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-137cffb2c97dd5"></a>

### `is_hide_on_checkable_item_selection() → bool`

[popup_menu.cpp, строка 3258](../source/scene/7ee2fe488be402.html#f132)

Возвращает значение свойства `hide_on_checkable_item_selection`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-224929c04240ad"></a>

### `set_hide_on_state_item_selection(enable: bool) → void`

Записывает значение свойства `hide_on_state_item_selection`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c624f6f0b8d22"></a>

### `is_hide_on_state_item_selection() → bool`

Возвращает значение свойства `hide_on_state_item_selection`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-594c311c93230a"></a>

### `set_submenu_popup_delay(seconds: float) → void`

[popup_menu.cpp, строка 3270](../source/scene/7ee2fe488be402.html#f135)

Записывает значение свойства `submenu_popup_delay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ce590c46497bb5"></a>

### `get_submenu_popup_delay() → float`

[popup_menu.cpp, строка 3278](../source/scene/7ee2fe488be402.html#f136)

Возвращает значение свойства `submenu_popup_delay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b1185145f78866"></a>

### `set_allow_search(allow: bool) → void`

[popup_menu.cpp, строка 3282](../source/scene/7ee2fe488be402.html#f137)

Записывает значение свойства `allow_search`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-33c2b46e46a2e8"></a>

### `get_allow_search() → bool`

[popup_menu.cpp, строка 3286](../source/scene/7ee2fe488be402.html#f138)

Возвращает значение свойства `allow_search`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2b697830db438f"></a>

### `set_system_menu(system_menu_id: enum::NativeMenu.SystemMenus) → void`

[popup_menu.cpp, строка 192](../source/scene/7ee2fe488be402.html#f6)

Записывает значение свойства `system_menu_id`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ff85d5b27a5b65"></a>

### `get_system_menu() → enum::NativeMenu.SystemMenus`

[popup_menu.cpp, строка 202](../source/scene/7ee2fe488be402.html#f7)

Возвращает значение свойства `system_menu_id`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9af7c8c778af95"></a>

### `set_search_bar_enabled(enabled: bool) → void`

[popup_menu.cpp, строка 3290](../source/scene/7ee2fe488be402.html#f139)

Записывает значение свойства `search_bar_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-38fb12eb2a2a40"></a>

### `is_search_bar_enabled() → bool`

[popup_menu.cpp, строка 3295](../source/scene/7ee2fe488be402.html#f140)

Возвращает значение свойства `search_bar_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3a92c3fd85c4ec"></a>

### `set_search_bar_min_item_count(count: int) → void`

[popup_menu.cpp, строка 3299](../source/scene/7ee2fe488be402.html#f141)

Записывает значение свойства `search_bar_min_item_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f57d8b4ec8d2b6"></a>

### `get_search_bar_min_item_count() → int`

[popup_menu.cpp, строка 3305](../source/scene/7ee2fe488be402.html#f142)

Возвращает значение свойства `search_bar_min_item_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-890d780e01bdb2"></a>

### `set_search_bar_fuzzy_search_enabled(enabled: bool) → void`

[popup_menu.cpp, строка 3309](../source/scene/7ee2fe488be402.html#f143)

Записывает значение свойства `search_bar_fuzzy_search_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0c0fda70112606"></a>

### `is_search_bar_fuzzy_search_enabled() → bool`

[popup_menu.cpp, строка 3313](../source/scene/7ee2fe488be402.html#f144)

Возвращает значение свойства `search_bar_fuzzy_search_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1fc6b5911cdfe0"></a>

### `set_search_bar_fuzzy_search_max_misses(max_misses: int) → void`

[popup_menu.cpp, строка 3317](../source/scene/7ee2fe488be402.html#f145)

Записывает значение свойства `search_bar_fuzzy_search_max_misses`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c41e3f25dac569"></a>

### `get_search_bar_fuzzy_search_max_misses() → int`

[popup_menu.cpp, строка 3322](../source/scene/7ee2fe488be402.html#f146)

Возвращает значение свойства `search_bar_fuzzy_search_max_misses`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5f6468d2fe2aee"></a>

### `set_shrink_height(shrink: bool) → void`

[popup_menu.cpp, строка 3661](../source/scene/7ee2fe488be402.html#f155)

Записывает значение свойства `shrink_height`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-545844cbc935c6"></a>

### `get_shrink_height() → bool`

[popup_menu.cpp, строка 3665](../source/scene/7ee2fe488be402.html#f156)

Возвращает значение свойства `shrink_height`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8bb4213e40d41e"></a>

### `set_shrink_width(shrink: bool) → void`

[popup_menu.cpp, строка 3669](../source/scene/7ee2fe488be402.html#f157)

Записывает значение свойства `shrink_width`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9bb5a605df3dc9"></a>

### `get_shrink_width() → bool`

[popup_menu.cpp, строка 3673](../source/scene/7ee2fe488be402.html#f158)

Возвращает значение свойства `shrink_width`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/popup_menu.compat.inc](../source/scene/bb594a60df3628.html)
- [scene/gui/popup_menu.cpp](../source/scene/7ee2fe488be402.html)
- [scene/gui/popup_menu.h](../source/scene/752c8e10ec8637.html)
