# AcceptDialog

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Window](type-Window.md) → [Viewport](type-Viewport.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AcceptDialog.xml)

Базовый диалог, используемый для уведомления пользователя.

По умолчанию [AcceptDialog](type-AcceptDialog.md) позволяет только принять или закрыть диалоговое окно, результат один и тот же. Однако сигналы `confirmed` и `canceled` позволяют сделать эти два действия разными, а метод `add_button` позволяет добавлять пользовательские кнопки и действия.
**Примечание:** [AcceptDialog](type-AcceptDialog.md) по умолчанию невидим. Чтобы сделать его видимым, вызовите один из методов `popup_*` из [Window](type-Window.md) узла, например, `Window.popup_centered_clamped`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-0ef59629c31ac1"></a>

### `add_button(text: String, right: bool = false, action: String = "") → Button`

[dialogs.cpp, строка 343](../source/scene/3b16d3bb3bc83e.html#f24)

Добавляет кнопку с меткой `text` и настраиваемым параметром `action` в диалоговое окно и возвращает созданную кнопку.
Если `action` не пуст, нажатие кнопки сгенерирует сигнал `custom_action` с указанной строкой действия.
Если `true`, `right` разместит кнопку справа от всех родственных кнопок.
Вы можете использовать метод `remove_button` для удаления кнопки, созданной с помощью этого метода, из диалогового окна.

<a id="entry-747cc1cd689723"></a>

### `add_cancel_button(name: String) → Button`

[dialogs.cpp, строка 372](../source/scene/3b16d3bb3bc83e.html#f25)

Добавляет кнопку с меткой `name` и действие отмены в диалоговое окно и возвращает созданную кнопку.
Вы можете использовать метод `remove_button`, чтобы удалить кнопку, созданную с помощью этого метода, из диалогового окна.

<a id="entry-81d5eb4127240b"></a>

### `get_label() → Label`

[dialogs.h, строка 103](../source/scene/e891a994e08301.html#f3)

Возвращает метку, используемую для встроенного текста.
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-151f4747462132"></a>

### `get_ok_button() → Button`

[dialogs.h, строка 108](../source/scene/e891a994e08301.html#f4)

Возвращает экземпляр кнопки OK [Button](type-Button.md).
**Предупреждение:** Это обязательный внутренний узел, его удаление и освобождение может привести к сбою. Если вы хотите скрыть его или любой из его дочерних элементов, используйте их свойство `CanvasItem.visible`.

<a id="entry-f2d3663c808902"></a>

### `register_text_enter(line_edit: LineEdit) → void`

[dialogs.cpp, строка 218](../source/scene/3b16d3bb3bc83e.html#f17)

Регистрирует [LineEdit](type-LineEdit.md) в диалоге. При нажатии клавиши ввода диалог будет принят.

<a id="entry-1fcc36977bd79e"></a>

### `remove_button(button: Button) → void`

[dialogs.cpp, строка 385](../source/scene/3b16d3bb3bc83e.html#f26)

Удаляет кнопку `button` из диалогового окна. НЕ освобождает `button`. `button` должна быть [Button](type-Button.md), добавленной с помощью метода `add_button` или `add_cancel_button`. После удаления нажатие `button` больше не будет выдавать сигналы `custom_action` или `canceled` этого диалогового окна.

## Свойства

<a id="entry-2be4fd87567cfb"></a>

### `dialog_autowrap`

Тип `bool` · Запись `set_autowrap` · Чтение `has_autowrap` · По умолчанию `false`

Устанавливает автоматический перенос текста в диалоге.

<a id="entry-d17db8f9d11385"></a>

### `dialog_close_on_escape`

Тип `bool` · Запись `set_close_on_escape` · Чтение `get_close_on_escape` · По умолчанию `true`

Если `true`, диалоговое окно будет скрыто при нажатии действия `ui_close_dialog` (по умолчанию это действие привязано к клавише `Escape` или `Cmd + W` в macOS).

<a id="entry-b9b44fcf98098d"></a>

### `dialog_hide_on_ok`

Тип `bool` · Запись `set_hide_on_ok` · Чтение `get_hide_on_ok` · По умолчанию `true`

Если `true`, диалоговое окно будет скрыто при нажатии кнопки OK. Вы можете установить значение в `false` если хотите, например, сделать проверку ввода при получении сигнала `confirmed`, и обработать сокрытие диалога в своей собственной логике.
**Примечание:** Некоторые узлы, производные от этого класса, могут иметь другое значение по умолчанию, и потенциально их собственная встроенная логика переопределяет этот параметр. Например, [FileDialog](type-FileDialog.md) имеет значение по умолчанию `false` и собственный код проверки ввода, который вызывается при нажатии кнопки OK, который в конечном итоге скрывает диалог, если ввод является допустимым. Как таковое, это свойство не может быть использовано в [FileDialog](type-FileDialog.md) для отключения скрытия диалога при нажатии OK.

<a id="entry-98ddda275bb8e4"></a>

### `dialog_text`

Тип `String` · Запись `set_text` · Чтение `get_text` · По умолчанию `""`

Текст, отображаемый в диалоговом окне.

<a id="entry-8c5a79173be912"></a>

### `exclusive`

Тип `bool` · Запись `set_exclusive` · Чтение `is_exclusive` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, [Window](type-Window.md) будет в монопольном режиме. Монопольный режим всегда находится поверх родительского окна и блокирует весь ввод, идущий в родительское [Window](type-Window.md).
Для работы необходимо включить `transient`.

<a id="entry-55cb36ebda6996"></a>

### `keep_title_visible`

Тип `bool` · Запись `set_keep_title_visible` · Чтение `get_keep_title_visible` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, ширина [Window](type-Window.md) увеличивается, чтобы текст заголовка был полностью виден.

<a id="entry-85fef52ab7b465"></a>

### `maximize_disabled`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, кнопка разворачивания [Window](type-Window.md) отключена.
**Примечание:** Если отключены обе кнопки — сворачивания и разворачивания, — кнопки полностью скрыты, и видна только кнопка закрытия.
**Примечание:** Это свойство реализовано только в macOS и Windows.

<a id="entry-4b12d77b05b920"></a>

### `minimize_disabled`

Тип `bool` · Запись `set_flag` · Чтение `get_flag` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, кнопка сворачивания [Window](type-Window.md) отключена.
**Примечание:** Если отключены обе кнопки сворачивания и разворачивания, кнопки полностью скрыты, и видна только кнопка закрытия.
**Примечание:** Это свойство реализовано только в macOS и Windows.

<a id="entry-17cb544d86992b"></a>

### `ok_button_text`

Тип `String` · Запись `set_ok_button_text` · Чтение `get_ok_button_text` · По умолчанию `""`

Текст, отображаемый кнопкой OK (см. `get_ok_button`). Если пусто, будет использован текст по умолчанию.

<a id="entry-bec99cf984c07b"></a>

### `title`

Тип `String` · Запись `set_title` · Чтение `get_title` · Переопределяет `Window` · По умолчанию `"Alert!"`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Заголовок окна. Если [Window](type-Window.md) является собственным, стили заголовка, заданные в [Theme](type-Theme.md), не будут иметь никакого эффекта.

<a id="entry-63ef96043342f7"></a>

### `transient`

Тип `bool` · Запись `set_transient` · Чтение `is_transient` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, [Window](type-Window.md) является переходным, т. е. оно считается дочерним элементом другого [Window](type-Window.md). Переходное окно будет уничтожено вместе со своим переходным родителем и вернет фокус родителю при закрытии. Переходное окно отображается поверх неисключительного полноэкранного родительского окна. Переходные окна не могут переходить в полноэкранный режим.
Обратите внимание, что поведение может отличаться в зависимости от платформы.

<a id="entry-6e0f38fc1fae4b"></a>

### `visible`

Тип `bool` · Запись `set_visible` · Чтение `is_visible` · Переопределяет `Window` · По умолчанию `false`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, окно видимо.

<a id="entry-a592c89dffb8f0"></a>

### `wrap_controls`

Тип `bool` · Запись `set_wrap_controls` · Чтение `is_wrapping_controls` · Переопределяет `Window` · По умолчанию `true`

Свойство унаследовано от [Window](type-Window.md). Здесь приведено значение для AcceptDialog.

Если `true`, размер окна будет автоматически обновляться при добавлении или удалении дочернего узла, игнорируя `min_size`, если новый размер больше.
Если `false`, то вам необходимо вручную вызвать `child_controls_changed`.

## Элементы темы

<a id="entry-f4993da56a9fd4"></a>

### `buttons_min_height`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Минимальная высота каждой кнопки в нижнем ряду (например, OK/Отмена) в пикселях. Ее можно увеличить, чтобы кнопки с коротким текстом было легче нажимать/касать.

<a id="entry-50c353aa3790c5"></a>

### `buttons_min_width`

Категория темы `constant` · Тип `int` · По умолчанию `0`

Минимальная ширина каждой кнопки в нижнем ряду (например, OK/Отмена) в пикселях. Ее можно увеличить, чтобы кнопки с коротким текстом было легче нажимать/касать.

<a id="entry-660399a20c3716"></a>

### `buttons_separation`

Категория темы `constant` · Тип `int` · По умолчанию `10`

Размер вертикального пространства между содержимым диалогового окна и рядом кнопок.

<a id="entry-48355651c1e33d"></a>

### `panel`

Категория темы `style` · Тип `StyleBox`

Панель которая заполняет задний план окна.

## Сигналы

<a id="entry-e9068c8916bb5f"></a>

### `canceled()`

Вызывается при закрытии диалогового окна или нажатии кнопки, созданной с помощью `add_cancel_button`.

<a id="entry-17ee213bf73815"></a>

### `confirmed()`

Излучается при принятии диалога, т.е. когда нажата кнопка OK.

<a id="entry-0dc23fe5069a08"></a>

### `custom_action(action: StringName)`

[dialogs.h, строка 86](../source/scene/e891a994e08301.html#f2)

Генерируется при нажатии пользовательской кнопки с действием. См. `add_button`.

## Дополнительные методы в дампе Windows

<a id="entry-6c4977238d3463"></a>

### `set_hide_on_ok(enabled: bool) → void`

[dialogs.cpp, строка 185](../source/scene/3b16d3bb3bc83e.html#f9)

Записывает значение свойства `dialog_hide_on_ok`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0bcc3fe62867f8"></a>

### `get_hide_on_ok() → bool`

[dialogs.cpp, строка 189](../source/scene/3b16d3bb3bc83e.html#f10)

Возвращает значение свойства `dialog_hide_on_ok`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6cc138a4de5256"></a>

### `set_close_on_escape(enabled: bool) → void`

[dialogs.cpp, строка 193](../source/scene/3b16d3bb3bc83e.html#f11)

Записывает значение свойства `dialog_close_on_escape`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a3463ad266e723"></a>

### `get_close_on_escape() → bool`

[dialogs.cpp, строка 197](../source/scene/3b16d3bb3bc83e.html#f12)

Возвращает значение свойства `dialog_close_on_escape`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5bba3e1b735c5"></a>

### `set_text(text: String) → void`

[dialogs.cpp, строка 172](../source/scene/3b16d3bb3bc83e.html#f8)

Записывает значение свойства `dialog_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-20bf1ad53ba313"></a>

### `get_text() → String`

[dialogs.cpp, строка 168](../source/scene/3b16d3bb3bc83e.html#f7)

Возвращает значение свойства `dialog_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-21827502c6d909"></a>

### `set_autowrap(autowrap: bool) → void`

[dialogs.cpp, строка 201](../source/scene/3b16d3bb3bc83e.html#f13)

Записывает значение свойства `dialog_autowrap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-71973be668be97"></a>

### `has_autowrap() → bool`

[dialogs.cpp, строка 205](../source/scene/3b16d3bb3bc83e.html#f14)

Возвращает значение свойства `dialog_autowrap`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-96cc9dd31186a2"></a>

### `set_ok_button_text(text: String) → void`

[dialogs.cpp, строка 209](../source/scene/3b16d3bb3bc83e.html#f15)

Записывает значение свойства `ok_button_text`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b5497f9a759029"></a>

### `get_ok_button_text() → String`

[dialogs.cpp, строка 214](../source/scene/3b16d3bb3bc83e.html#f16)

Возвращает значение свойства `ok_button_text`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/dialogs.compat.inc](../source/scene/b7bbdc6c65bd08.html)
- [scene/gui/dialogs.cpp](../source/scene/3b16d3bb3bc83e.html)
- [scene/gui/dialogs.h](../source/scene/e891a994e08301.html)
