# NativeMenu

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/NativeMenu.xml)

Серверный интерфейс для собственных меню ОС.

[NativeMenu](type-NativeMenu.md) обрабатывает низкоуровневый доступ к собственной глобальной строке меню ОС и всплывающим меню.
**Примечание:** Это низкоуровневый API, рассмотрите возможность использования [MenuBar](type-MenuBar.md) с `MenuBar.prefer_global_menu`, установленным на `true`, и [PopupMenu](type-PopupMenu.md) с `PopupMenu.prefer_native_menu`, установленным на `true`.
Чтобы создать меню, используйте `create_menu`, добавьте пункты меню с помощью методов `add_*_item`. Чтобы удалить меню, используйте `free_menu`.


```
var menu

func _menu_callback(item_id):
	if item_id == "ITEM_CUT":
		cut()
	elif item_id == "ITEM_COPY":
		copy()
	elif item_id == "ITEM_PASTE":
		paste()

func _enter_tree():
	# Создайте новое меню и добавьте пункты:
	menu = NativeMenu.create_menu()
	NativeMenu.add_item(menu, "Cut", _menu_callback, Callable(), "ITEM_CUT")
	NativeMenu.add_item(menu, "Copy", _menu_callback, Callable(), "ITEM_COPY")
	NativeMenu.add_separator(menu)
	NativeMenu.add_item(menu, "Paste", _menu_callback, Callable(), "ITEM_PASTE")

func _on_button_pressed():
	# Показать всплывающее меню в позиции мыши:
	NativeMenu.popup(menu, DisplayServer.mouse_get_position())

func _exit_tree():
	# Удалить меню, когда оно больше не нужно:
	NativeMenu.free_menu(menu)
```

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-d31fcb12d0c511"></a>

### `add_check_item(rid: RID, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 243](../source/servers/063fef75879130.html#f22)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый отмечаемый элемент с текстом `label` в глобальное меню `rid`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно можно определить `accelerator`, который представляет собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-c4dedb4d7bfa1c"></a>

### `add_icon_check_item(rid: RID, icon: Texture2D, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 253](../source/servers/063fef75879130.html#f24)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый отмечаемый элемент с текстом `label` и значком `icon` в глобальное меню `rid`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно можно определить `accelerator`, который представляет собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-db9706ab1b9774"></a>

### `add_icon_item(rid: RID, icon: Texture2D, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 248](../source/servers/063fef75879130.html#f23)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с текстом `label` и значком `icon` в глобальное меню `rid`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно можно определить `accelerator`, который представляет собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-ace8a8cb0f33c0"></a>

### `add_icon_radio_check_item(rid: RID, icon: Texture2D, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 263](../source/servers/063fef75879130.html#f26)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с возможностью радио-отметки с текстом `label` и значком `icon` в глобальное меню `rid`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно можно определить `accelerator`, который представляет собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Элементы с возможностью радио-отметки просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-cdd7605a435bbd"></a>

### `add_item(rid: RID, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 238](../source/servers/063fef75879130.html#f21)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с текстом `label` в глобальное меню `rid`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно можно определить `accelerator`, который представляет собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Вызываемые `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-ffbf9d3fde71c6"></a>

### `add_multistate_item(rid: RID, label: String, max_states: int, default_state: int, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 268](../source/servers/063fef75879130.html#f27)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с текстом `label` в глобальное меню `rid`.
В отличие от обычных двоичных элементов, элементы с несколькими состояниями могут иметь более двух состояний, как определено `max_states`. Каждое нажатие или активация элемента увеличит состояние на единицу. Значение по умолчанию определяется `default_state`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Необязательно может быть определен `accelerator`, представляющий собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** По умолчанию нет указания на текущее состояние элемента, его следует изменить вручную.
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-955e330063323e"></a>

### `add_radio_check_item(rid: RID, label: String, callback: Callable = Callable(), key_callback: Callable = Callable(), tag: Variant = null, accelerator: int = 0, index: int = -1) → int`

[native_menu.cpp, строка 258](../source/servers/063fef75879130.html#f25)

Аргумент `accelerator` · Перечисление `Key`

Добавляет новый элемент с возможностью радио-отметки с текстом `label` в глобальное меню `rid`.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
Дополнительно можно определить `accelerator`, который представляет собой сочетание клавиш, которое можно нажать для вызова кнопки меню, даже если оно в данный момент не открыто. `accelerator` обычно представляет собой комбинацию `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Элементы с возможностью радио-отметки просто отображают галочку, но не имеют встроенного поведения проверки и должны быть отмечены/сняты вручную. См. `set_item_checked` для получения дополнительной информации о том, как управлять этим.
**Примечание:** Вызываемые объекты `callback` и `key_callback` должны принимать ровно один параметр Variant, параметр, переданный в вызываемые объекты, будет значением, переданным в `tag`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** В Windows `accelerator` и `key_callback` игнорируются.

<a id="entry-9179f26d3a824e"></a>

### `add_separator(rid: RID, index: int = -1) → int`

[native_menu.cpp, строка 273](../source/servers/063fef75879130.html#f28)

Добавляет разделитель между элементами в глобальное меню `rid`. Разделители также занимают индекс.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-f60df21b9a35b5"></a>

### `add_submenu_item(rid: RID, label: String, submenu_rid: RID, tag: Variant = null, index: int = -1) → int`

[native_menu.cpp, строка 233](../source/servers/063fef75879130.html#f20)

Добавляет элемент, который будет действовать как подменю глобального меню `rid`. Аргумент `submenu_rid` — это RID глобального меню, которое будет показано при щелчке по элементу.
Возвращает индекс вставленного элемента, он не обязательно будет таким же, как значение `index`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-d3860dbf1d0d0b"></a>

### `clear(rid: RID) → void`

[native_menu.cpp, строка 468](../source/servers/063fef75879130.html#f69)

Удаляет все элементы из глобального меню `rid`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-4ec97b224497d6"></a>

### `create_menu() → RID`

[native_menu.cpp, строка 174](../source/servers/063fef75879130.html#f7)

Создает новый глобальный объект меню.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-2c2d8cf2a8b059"></a>

### `find_item_index_with_submenu(rid: RID, submenu_rid: RID) → int`

[native_menu.cpp, строка 288](../source/servers/063fef75879130.html#f31)

Модификаторы `const`

Возвращает индекс элемента с подменю, указанным в `submenu_rid`. Индексы автоматически присваиваются каждому элементу движком.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-70428b3d2d4a2b"></a>

### `find_item_index_with_tag(rid: RID, tag: Variant) → int`

[native_menu.cpp, строка 283](../source/servers/063fef75879130.html#f30)

Модификаторы `const`

Возвращает индекс элемента с указанным `tag`. Индексы автоматически присваиваются каждому элементу движком.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-a0b29f5097240f"></a>

### `find_item_index_with_text(rid: RID, text: String) → int`

[native_menu.cpp, строка 278](../source/servers/063fef75879130.html#f29)

Модификаторы `const`

Возвращает индекс элемента с указанным `text`. Индексы автоматически присваиваются каждому элементу движком.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-50f532404aee4e"></a>

### `free_menu(rid: RID) → void`

[native_menu.cpp, строка 184](../source/servers/063fef75879130.html#f9)

Освобождает глобальный объект меню, созданный этим [NativeMenu](type-NativeMenu.md).
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-9ef3ceefa9dd95"></a>

### `get_item_accelerator(rid: RID, idx: int) → int`

[native_menu.cpp, строка 341](../source/servers/063fef75879130.html#f40)

Модификаторы `const`

Перечисление результата `Key`

Возвращает ускоритель элемента по индексу `idx`. Ускорители — это специальные комбинации клавиш, которые активируют элемент, независимо от того, какой элемент управления находится в фокусе.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-a914f60142b25d"></a>

### `get_item_callback(rid: RID, idx: int) → Callable`

[native_menu.cpp, строка 316](../source/servers/063fef75879130.html#f35)

Модификаторы `const`

Возвращает обратный вызов элемента с индексом `idx`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-370c5a41b50bfd"></a>

### `get_item_count(rid: RID) → int`

[native_menu.cpp, строка 454](../source/servers/063fef75879130.html#f66)

Модификаторы `const`

Возвращает количество пунктов в глобальном меню `rid`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-ea82b3074ae648"></a>

### `get_item_icon(rid: RID, idx: int) → Texture2D`

[native_menu.cpp, строка 371](../source/servers/063fef75879130.html#f46)

Модификаторы `const`

Возвращает значок элемента по индексу `idx`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-320c274da19c48"></a>

### `get_item_indentation_level(rid: RID, idx: int) → int`

[native_menu.cpp, строка 376](../source/servers/063fef75879130.html#f47)

Модификаторы `const`

Возвращает горизонтальное смещение элемента по указанному `idx`.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-2f96715abbd039"></a>

### `get_item_key_callback(rid: RID, idx: int) → Callable`

[native_menu.cpp, строка 321](../source/servers/063fef75879130.html#f36)

Модификаторы `const`

Возвращает обратный вызов ускорителя элемента по индексу `idx`.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-9ae066e4f255f9"></a>

### `get_item_max_states(rid: RID, idx: int) → int`

[native_menu.cpp, строка 366](../source/servers/063fef75879130.html#f45)

Модификаторы `const`

Возвращает количество состояний элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-0c7e0aa90e619b"></a>

### `get_item_state(rid: RID, idx: int) → int`

[native_menu.cpp, строка 361](../source/servers/063fef75879130.html#f44)

Модификаторы `const`

Возвращает состояние элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-83be9d447d0716"></a>

### `get_item_submenu(rid: RID, idx: int) → RID`

[native_menu.cpp, строка 336](../source/servers/063fef75879130.html#f39)

Модификаторы `const`

Возвращает идентификатор подменю элемента с индексом `idx`. Подробнее о том, как добавить подменю, см. в `add_submenu_item`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-d13c41ddb54cb6"></a>

### `get_item_tag(rid: RID, idx: int) → Variant`

[native_menu.cpp, строка 326](../source/servers/063fef75879130.html#f37)

Модификаторы `const`

Возвращает метаданные указанного элемента, которые могут быть любого типа. Вы можете задать их с помощью `set_item_tag`, который обеспечивает простой способ назначения контекстных данных элементам.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-89bb18a6142ab3"></a>

### `get_item_text(rid: RID, idx: int) → String`

[native_menu.cpp, строка 331](../source/servers/063fef75879130.html#f38)

Модификаторы `const`

Возвращает текст элемента по индексу `idx`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-6e98ccb65cb264"></a>

### `get_item_tooltip(rid: RID, idx: int) → String`

[native_menu.cpp, строка 356](../source/servers/063fef75879130.html#f43)

Модификаторы `const`

Возвращает подсказку, связанную с указанным индексом `idx`.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-2fb3c829e44e55"></a>

### `get_minimum_width(rid: RID) → float`

[native_menu.cpp, строка 228](../source/servers/063fef75879130.html#f19)

Модификаторы `const`

Возвращает минимальную ширину глобального меню.
**Примечание:** Этот метод реализован только на macOS.

<a id="entry-839cb04b39c32d"></a>

### `get_popup_close_callback(rid: RID) → Callable`

[native_menu.cpp, строка 214](../source/servers/063fef75879130.html#f16)

Модификаторы `const`

Возвращает глобальный обратный вызов закрытия меню.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-949eee8a27350a"></a>

### `get_popup_open_callback(rid: RID) → Callable`

[native_menu.cpp, строка 205](../source/servers/063fef75879130.html#f14)

Модификаторы `const`

Возвращает глобальный обратный вызов открытия меню.
**Примечание:** Этот метод реализован только на macOS.

<a id="entry-c0973c98886eb1"></a>

### `get_size(rid: RID) → Vector2`

[native_menu.cpp, строка 188](../source/servers/063fef75879130.html#f10)

Модификаторы `const`

Возвращает глобальный размер меню.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-5626a2016f7b9e"></a>

### `get_system_menu(menu_id: int) → RID`

[native_menu.cpp, строка 143](../source/servers/063fef75879130.html#f3)

Модификаторы `const`

Аргумент `menu_id` · Перечисление `NativeMenu.SystemMenus`

Возвращает RID специального системного меню.
**Примечание:** Этот метод реализован только на macOS.

<a id="entry-433571d0524d0a"></a>

### `get_system_menu_name(menu_id: int) → String`

[native_menu.cpp, строка 148](../source/servers/063fef75879130.html#f4)

Модификаторы `const`

Аргумент `menu_id` · Перечисление `NativeMenu.SystemMenus`

Возвращает читаемое имя специального системного меню.
**Примечание:** Этот метод реализован только на macOS.

<a id="entry-ff360f20f30fd3"></a>

### `get_system_menu_text(menu_id: int) → String`

[native_menu.cpp, строка 165](../source/servers/063fef75879130.html#f5)

Модификаторы `const`

Аргумент `menu_id` · Перечисление `NativeMenu.SystemMenus`

Возвращает текст пункта системного меню.
**Примечание:** Этот метод реализован в macOS.

<a id="entry-3dfd8c28d3a75b"></a>

### `has_feature(feature: int) → bool`

[native_menu.cpp, строка 135](../source/servers/063fef75879130.html#f1)

Модификаторы `const`

Аргумент `feature` · Перечисление `NativeMenu.Feature`

Возвращает `true`, если указанная `feature` поддерживается текущим [NativeMenu](type-NativeMenu.md), `false` в противном случае.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-8d77760175849b"></a>

### `has_menu(rid: RID) → bool`

[native_menu.cpp, строка 179](../source/servers/063fef75879130.html#f8)

Модификаторы `const`

Возвращает `true`, если `rid` является допустимым глобальным меню.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-cb3d923fe6ba51"></a>

### `has_system_menu(menu_id: int) → bool`

[native_menu.cpp, строка 139](../source/servers/063fef75879130.html#f2)

Модификаторы `const`

Аргумент `menu_id` · Перечисление `NativeMenu.SystemMenus`

Возвращает `true`, если поддерживается специальное системное меню.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-aa733594be56a8"></a>

### `is_item_checkable(rid: RID, idx: int) → bool`

[native_menu.cpp, строка 306](../source/servers/063fef75879130.html#f33)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` можно отметить каким-либо образом, например, если у него есть флажок или переключатель.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-129f6fea2eaeb1"></a>

### `is_item_checked(rid: RID, idx: int) → bool`

[native_menu.cpp, строка 301](../source/servers/063fef75879130.html#f32)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` можно отметить каким-либо образом, например, если у него есть флажок или переключатель.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-38936c75d94d58"></a>

### `is_item_disabled(rid: RID, idx: int) → bool`

[native_menu.cpp, строка 346](../source/servers/063fef75879130.html#f41)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` отключен. Когда он отключен, его нельзя выбрать или вызвать его действие.
См. `set_item_disabled` для получения дополнительной информации о том, как отключить элемент.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-d7529f25d0be17"></a>

### `is_item_hidden(rid: RID, idx: int) → bool`

[native_menu.cpp, строка 351](../source/servers/063fef75879130.html#f42)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` скрыт.
См. `set_item_hidden` для получения дополнительной информации о том, как скрыть элемент.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-06470aac4958db"></a>

### `is_item_radio_checkable(rid: RID, idx: int) → bool`

[native_menu.cpp, строка 311](../source/servers/063fef75879130.html#f34)

Модификаторы `const`

Возвращает `true`, если элемент с индексом `idx` имеет возможность отмечать в стиле радиокнопки.
**Примечание:** Это чисто косметическое действие; необходимо добавить логику для отметки/снятия отметки элементов в группах радиокнопок.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-35b0958bb7224b"></a>

### `is_opened(rid: RID) → bool`

[native_menu.cpp, строка 219](../source/servers/063fef75879130.html#f17)

Модификаторы `const`

Возвращает `true`, если меню в данный момент открыто.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-2abd83f0402b4c"></a>

### `is_system_menu(rid: RID) → bool`

[native_menu.cpp, строка 459](../source/servers/063fef75879130.html#f67)

Модификаторы `const`

Возврат `true` — глобальное меню — это специальное системное меню.
**Примечание:** Этот метод реализован только на macOS.

<a id="entry-d6f3e65d9a9d8e"></a>

### `popup(rid: RID, position: Vector2i) → void`

[native_menu.cpp, строка 193](../source/servers/063fef75879130.html#f11)

Показывает глобальное меню в `position` в экранных координатах.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-894be0372b71de"></a>

### `remove_item(rid: RID, idx: int) → void`

[native_menu.cpp, строка 464](../source/servers/063fef75879130.html#f68)

Удаляет элемент с индексом `idx` из глобального меню `rid`.
**Примечание:** Индексы элементов после удаленного элемента будут смещены на единицу.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-534d7088c8114e"></a>

### `set_interface_direction(rid: RID, is_rtl: bool) → void`

[native_menu.cpp, строка 197](../source/servers/063fef75879130.html#f12)

Устанавливает направление макета текста меню справа налево, если `is_rtl` равен `true`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-f4f928c6e09f89"></a>

### `set_item_accelerator(rid: RID, idx: int, keycode: int) → void`

[native_menu.cpp, строка 417](../source/servers/063fef75879130.html#f57)

Аргумент `keycode` · Перечисление `Key`

Устанавливает акселератор элемента с индексом `idx`. `keycode` может быть одним `Key` или комбинацией `KeyModifierMask` и `Key` с использованием побитового ИЛИ, например `KEY_MASK_CTRL | KEY_A` (`Ctrl + A`).
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-f284e273776113"></a>

### `set_item_callback(rid: RID, idx: int, callback: Callable) → void`

[native_menu.cpp, строка 393](../source/servers/063fef75879130.html#f51)

Устанавливает обратный вызов элемента с индексом `idx`. Обратный вызов отправляется при нажатии элемента.
**Примечание:** Вызываемый `callback` должен принимать ровно один параметр Variant, параметр, переданный в вызываемый, будет значением, переданным параметру `tag` при создании элемента меню.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-aa212b894c365d"></a>

### `set_item_checkable(rid: RID, idx: int, checkable: bool) → void`

[native_menu.cpp, строка 385](../source/servers/063fef75879130.html#f49)

Устанавливает, есть ли у элемента с индексом `idx` флажок. Если `false`, задает тип элемента как обычный текст.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-cd51430e4571b8"></a>

### `set_item_checked(rid: RID, idx: int, checked: bool) → void`

[native_menu.cpp, строка 381](../source/servers/063fef75879130.html#f48)

Устанавливает статус checkstate (контрольное состояние) элемента по индексу `idx`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-7983f3f6940aa4"></a>

### `set_item_disabled(rid: RID, idx: int, disabled: bool) → void`

[native_menu.cpp, строка 421](../source/servers/063fef75879130.html#f58)

Включает/отключает элемент с индексом `idx`. Когда он отключен, его нельзя выбрать и его действие нельзя вызвать.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-bf4c2cfe0cb045"></a>

### `set_item_hidden(rid: RID, idx: int, hidden: bool) → void`

[native_menu.cpp, строка 425](../source/servers/063fef75879130.html#f59)

Скрывает/показывает элемент с индексом `idx`. Когда он скрыт, элемент не отображается в меню и его действие не может быть вызвано.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-bfdddfa0f9db9a"></a>

### `set_item_hover_callbacks(rid: RID, idx: int, callback: Callable) → void`

[native_menu.cpp, строка 401](../source/servers/063fef75879130.html#f53)

Устанавливает обратный вызов элемента с индексом `idx`. Обратный вызов срабатывает при наведении на элемент.
**Примечание:** Вызываемый `callback` должен принимать ровно один параметр Variant, параметр, переданный в вызываемый, будет значением, переданным параметру `tag` при создании элемента меню.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-066a0ab9d53ce5"></a>

### `set_item_icon(rid: RID, idx: int, icon: Texture2D) → void`

[native_menu.cpp, строка 441](../source/servers/063fef75879130.html#f63)

Заменяет значок [Texture2D](type-Texture2D.md) указанного `idx`.
**Примечание:** Этот метод реализован в macOS и Windows.
**Примечание:** Этот метод не поддерживается элементами меню Dock macOS.

<a id="entry-620b30f62a64ee"></a>

### `set_item_indentation_level(rid: RID, idx: int, level: int) → void`

[native_menu.cpp, строка 445](../source/servers/063fef75879130.html#f64)

Устанавливает горизонтальное смещение элемента по указанному `idx`.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-d8b100f34d1f7b"></a>

### `set_item_index(rid: RID, idx: int, target_idx: int) → int`

[native_menu.cpp, строка 449](../source/servers/063fef75879130.html#f65)

Изменяет индекс элемента с индексом `idx` на индекс `target_idx`. Это можно использовать для перемещения элемента выше других элементов.
Возвращает новый индекс перемещенного элемента, не гарантируется, что он будет совпадать с `target_idx`.
**Примечание:** Индексы любых элементов между индексом `idx` и индексом `target_idx` будут сдвинуты на единицу.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-54f4565cc95725"></a>

### `set_item_key_callback(rid: RID, idx: int, key_callback: Callable) → void`

[native_menu.cpp, строка 397](../source/servers/063fef75879130.html#f52)

Устанавливает обратный вызов элемента с индексом `idx`. Обратный вызов отправляется при активации его ускорителя.
**Примечание:** Вызываемый объект `key_callback` должен принимать ровно один параметр Variant, параметр, переданный в вызываемый объект, будет значением, переданным параметру `tag` при создании элемента меню.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-ab7da4392249db"></a>

### `set_item_max_states(rid: RID, idx: int, max_states: int) → void`

[native_menu.cpp, строка 437](../source/servers/063fef75879130.html#f62)

Устанавливает номер состояния элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-fdfcc2c972b86b"></a>

### `set_item_radio_checkable(rid: RID, idx: int, checkable: bool) → void`

[native_menu.cpp, строка 389](../source/servers/063fef75879130.html#f50)

Устанавливает тип элемента с указанным индексом `idx` на радиокнопку. Если `false`, устанавливает тип элемента на обычный текст.
**Примечание:** Это чисто косметическое действие; необходимо добавить логику для установки/снятия отметок элементов в группах радиокнопок.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-cd6c0aabbfef71"></a>

### `set_item_state(rid: RID, idx: int, state: int) → void`

[native_menu.cpp, строка 433](../source/servers/063fef75879130.html#f61)

Устанавливает состояние элемента с несколькими состояниями. Подробности см. в `add_multistate_item`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-45265b15644e7b"></a>

### `set_item_submenu(rid: RID, idx: int, submenu_rid: RID) → void`

[native_menu.cpp, строка 413](../source/servers/063fef75879130.html#f56)

Устанавливает RID подменю элемента с индексом `idx`. Подменю — это глобальное меню, которое будет показано при щелчке по элементу.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-f7d6265011132c"></a>

### `set_item_tag(rid: RID, idx: int, tag: Variant) → void`

[native_menu.cpp, строка 405](../source/servers/063fef75879130.html#f54)

Устанавливает метаданные элемента, которые могут быть любого типа. Позже вы можете получить их с помощью `get_item_tag`, который предоставляет простой способ назначения контекстных данных элементам.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-9b0eb223384601"></a>

### `set_item_text(rid: RID, idx: int, text: String) → void`

[native_menu.cpp, строка 409](../source/servers/063fef75879130.html#f55)

Устанавливает текст элемента по индексу `idx`.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-cd06818172a491"></a>

### `set_item_tooltip(rid: RID, idx: int, tooltip: String) → void`

[native_menu.cpp, строка 429](../source/servers/063fef75879130.html#f60)

Устанавливает подсказку [String](type-String.md) элемента по указанному индексу `idx`.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-796d5c953cdfad"></a>

### `set_minimum_width(rid: RID, width: float) → void`

[native_menu.cpp, строка 224](../source/servers/063fef75879130.html#f18)

Устанавливает минимальную ширину глобального меню.
**Примечание:** Этот метод реализован только на macOS.

<a id="entry-9082b87ba19730"></a>

### `set_popup_close_callback(rid: RID, callback: Callable) → void`

[native_menu.cpp, строка 210](../source/servers/063fef75879130.html#f15)

Регистрирует callable, которые можно вызывать, когда меню вот-вот отобразится.
**Примечание:** ОС может имитировать открытие меню для отслеживания изменений пунктов меню и глобальных сочетаний клавиш, в этом случае соответствующий обратный вызов закрытия не запускается. Используйте `is_opened`, чтобы проверить, открыто ли меню в данный момент.
**Примечание:** Этот метод реализован в macOS и Windows.

<a id="entry-0e332b6f3fdc7a"></a>

### `set_popup_open_callback(rid: RID, callback: Callable) → void`

[native_menu.cpp, строка 201](../source/servers/063fef75879130.html#f13)

Регистры, которые можно вызвать для испускания после закрытия меню.
**Примечание:** Этот метод реализован только в macOS.

<a id="entry-07662d363c8541"></a>

### `set_system_menu_text(menu_id: int, name: String) → void`

[native_menu.cpp, строка 170](../source/servers/063fef75879130.html#f6)

Аргумент `menu_id` · Перечисление `NativeMenu.SystemMenus`

Устанавливает текст пункта системного меню.
**Примечание:** Этот метод реализован в macOS.

## Константы и перечисления

<a id="entry-f13611bbb9541b"></a>

### `FEATURE_GLOBAL_MENU`

Значение `0` · Перечисление `Feature`

[NativeMenu](type-NativeMenu.md) поддерживает собственное глобальное главное меню.

<a id="entry-3b0ce30f9e203b"></a>

### `FEATURE_POPUP_MENU`

Значение `1` · Перечисление `Feature`

[NativeMenu](type-NativeMenu.md) поддерживает собственные всплывающие меню.

<a id="entry-9dd1ed081cce1d"></a>

### `FEATURE_OPEN_CLOSE_CALLBACK`

Значение `2` · Перечисление `Feature`

[NativeMenu](type-NativeMenu.md) поддерживает обратные вызовы открытия и закрытия меню.

<a id="entry-187c7387fccf44"></a>

### `FEATURE_HOVER_CALLBACK`

Значение `3` · Перечисление `Feature`

[NativeMenu](type-NativeMenu.md) поддерживает обратный вызов при наведении на пункт меню.

<a id="entry-774d7bdd222003"></a>

### `FEATURE_KEY_CALLBACK`

Значение `4` · Перечисление `Feature`

[NativeMenu](type-NativeMenu.md) поддерживает обратный вызов ускорителя/клавиши пункта меню.

<a id="entry-cbbda391c21def"></a>

### `INVALID_MENU_ID`

Значение `0` · Перечисление `SystemMenus`

Неверный идентификатор специального системного меню.

<a id="entry-cfd9b918160868"></a>

### `MAIN_MENU_ID`

Значение `1` · Перечисление `SystemMenus`

Глобальный идентификатор главного меню.

<a id="entry-ccb8506f8a88cd"></a>

### `APPLICATION_MENU_ID`

Значение `2` · Перечисление `SystemMenus`

Идентификатор меню приложения (первое меню после меню «Apple» в macOS).

<a id="entry-1b727b551cdff9"></a>

### `WINDOW_MENU_ID`

Значение `3` · Перечисление `SystemMenus`

Идентификатор меню «Window» (в macOS это меню включает стандартные элементы управления окнами и список открытых окон).

<a id="entry-fecc0466eea3ee"></a>

### `HELP_MENU_ID`

Значение `4` · Перечисление `SystemMenus`

Идентификатор меню «Справка» (в macOS это меню включает панель поиска справки).

<a id="entry-ad213428ec9a1d"></a>

### `DOCK_MENU_ID`

Значение `5` · Перечисление `SystemMenus`

Идентификатор контекстного меню значка Dock (в macOS это меню включает стандартные элементы управления приложениями и список открытых окон).

## Реализация в исходниках

- [servers/display/native_menu.cpp](../source/servers/063fef75879130.html)
- [servers/display/native_menu.h](../source/servers/d39376c2cac28b.html)
