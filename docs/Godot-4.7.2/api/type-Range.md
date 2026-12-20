# Range

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Range.xml)

Абстрактный базовый класс для элементов управления, представляющих число в диапазоне.

Range — абстрактный базовый класс для элементов управления, представляющих число в диапазоне, с использованием настроенного размера `step` и `page`. См. например, [ScrollBar](type-ScrollBar.md) и [Slider](type-Slider.md) для примеров узлов более высокого уровня, использующих Range.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-2fc01ab3798796"></a>

### `_value_changed(new_value: float) → void`

[range.cpp, строка 86](../source/scene/925c0d7b4f2f7d.html#f2)

Модификаторы `virtual`

Вызывается при изменении значения [Range](type-Range.md) (при соблюдении тех же условий, что и `value_changed`).

<a id="entry-8162afa4b32e83"></a>

### `set_value_no_signal(value: float) → void`

[range.cpp, строка 215](../source/scene/925c0d7b4f2f7d.html#f15)

Устанавливает текущее значение [Range](type-Range.md) на указанное `value` без передачи сигнала `value_changed`.

<a id="entry-fa2e3e553a44fb"></a>

### `share(with: Node) → void`

[range.cpp, строка 346](../source/scene/925c0d7b4f2f7d.html#f28)

Связывает два [Range](type-Range.md) вместе с любыми диапазонами, ранее сгруппированными с любым из них. Когда любая из переменных-членов диапазона изменяется, она поделится новым значением со всеми другими диапазонами в своей группе.

<a id="entry-b25c1098df86e5"></a>

### `unshare() → void`

[range.cpp, строка 354](../source/scene/925c0d7b4f2f7d.html#f29)

Запрещает [Range](type-Range.md) совместно использовать свои переменные-члены с другими.

## Свойства

<a id="entry-fbab810cf6e324"></a>

### `allow_greater`

Тип `bool` · Запись `set_allow_greater` · Чтение `is_greater_allowed` · По умолчанию `false`

Если `true`, `value` может быть больше, чем `max_value`.

<a id="entry-4059ba88801b19"></a>

### `allow_lesser`

Тип `bool` · Запись `set_allow_lesser` · Чтение `is_lesser_allowed` · По умолчанию `false`

Если `true`, `value` может быть меньше, чем `min_value`.

<a id="entry-f8de0be300a1ad"></a>

### `exp_edit`

Тип `bool` · Запись `set_exp_ratio` · Чтение `is_ratio_exp` · По умолчанию `false`

Если `true`, а `min_value` больше или равно `0`, `value` будет представлено экспоненциально, а не линейно.

<a id="entry-d6e67f05024916"></a>

### `max_value`

Тип `float` · Запись `set_max` · Чтение `get_max` · По умолчанию `100.0`

Максимальное значение. Диапазон ограничивается, если `value` больше, чем `max_value`.

<a id="entry-287985a09ab7fc"></a>

### `min_value`

Тип `float` · Запись `set_min` · Чтение `get_min` · По умолчанию `0.0`

Минимальное значение. Диапазон ограничивается, если `value` меньше `min_value`.

<a id="entry-7fda44d709292f"></a>

### `page`

Тип `float` · Запись `set_page` · Чтение `get_page` · По умолчанию `0.0`

Размер страницы. Используется в основном для [ScrollBar](type-ScrollBar.md). Длина захвата [ScrollBar](type-ScrollBar.md) — это размер [ScrollBar](type-ScrollBar.md), умноженный на `page` и на разницу между `min_value` и `max_value`.

<a id="entry-293f1ec79ab79d"></a>

### `ratio`

Тип `float` · Запись `set_as_ratio` · Чтение `get_as_ratio`

Значение отображается в диапазоне от 0 до 1.

<a id="entry-0aa45b467dd48f"></a>

### `rounded`

Тип `bool` · Запись `set_use_rounded_values` · Чтение `is_using_rounded_values` · По умолчанию `false`

Если `true`, `value` всегда будет округляться до ближайшего целого числа.

<a id="entry-e89628ccaf1ae6"></a>

### `size_flags_vertical`

Тип `int` · Запись `set_v_size_flags` · Чтение `get_v_size_flags` · Переопределяет `Control` · Перечисление `Control.SizeFlags` · Битовая маска `true` · По умолчанию `0`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для Range.

Сообщает родительским узлам [Container](type-Container.md), как они должны изменить размер и разместить узел на оси Y. Используйте комбинацию констант `SizeFlags`, чтобы изменить флаги. Посмотрите константы, чтобы узнать, что делает каждая из них.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · По умолчанию `0.01`

Если значение параметра `value` больше `0.0`, оно всегда будет округляться до кратного значения этого свойства, превышающего `min_value`. Например, если `min_value` равно `0.1`, а step равно `0.2`, то значение параметра `value` будет ограничено значениями `0.1`, `0.3`, `0.5` и так далее. Если `rounded` также равно `true`, значение параметра `value` сначала будет округляться до кратного значения этого свойства, а затем до ближайшего целого числа.

<a id="entry-cd3363336b011d"></a>

### `value`

Тип `float` · Запись `set_value` · Чтение `get_value` · По умолчанию `0.0`

Текущее значение диапазона. Изменение этого свойства (даже через код) вызовет сигнал `value_changed`. Используйте `set_value_no_signal`, если хотите этого избежать.

## Сигналы

<a id="entry-a888c4baed88ac"></a>

### `changed()`

Выдается при изменении `min_value`, `max_value`, `page` или `step`.

<a id="entry-097c4833e43af1"></a>

### `value_changed(value: float)`

Вызывается при изменении `value`. При использовании на [Slider](type-Slider.md) вызывается непрерывно во время перетаскивания (потенциально каждый кадр). Если вы выполняете затратную операцию в функции, подключенной к `value_changed`, рассмотрите возможность использования *debouncing* [Timer](type-Timer.md), чтобы вызывать функцию реже.
**Примечание:** В отличие от сигналов, таких как `LineEdit.text_changed`, `value_changed` также вызывается, когда `value` устанавливается напрямую через код.

## Дополнительные методы в дампе Windows

<a id="entry-3d7fe5c1a414cd"></a>

### `get_value() → float`

[range.cpp, строка 281](../source/scene/925c0d7b4f2f7d.html#f20)

Возвращает значение свойства `value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-782bd7ffe9a79c"></a>

### `get_min() → float`

[range.cpp, строка 285](../source/scene/925c0d7b4f2f7d.html#f21)

Возвращает значение свойства `min_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-32f027d6cf184b"></a>

### `get_max() → float`

[range.cpp, строка 289](../source/scene/925c0d7b4f2f7d.html#f22)

Возвращает значение свойства `max_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d10f1ce50fee30"></a>

### `get_step() → float`

[range.cpp, строка 293](../source/scene/925c0d7b4f2f7d.html#f23)

Возвращает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94cb9dfb5ac4b5"></a>

### `get_page() → float`

[range.cpp, строка 297](../source/scene/925c0d7b4f2f7d.html#f24)

Возвращает значение свойства `page`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a75674f9cc61b3"></a>

### `get_as_ratio() → float`

[range.cpp, строка 321](../source/scene/925c0d7b4f2f7d.html#f26)

Возвращает значение свойства `ratio`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-581555ee83876e"></a>

### `set_value(value: float) → void`

[range.cpp, строка 172](../source/scene/925c0d7b4f2f7d.html#f12)

Записывает значение свойства `value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bebd82361abebb"></a>

### `set_min(minimum: float) → void`

[range.cpp, строка 224](../source/scene/925c0d7b4f2f7d.html#f16)

Записывает значение свойства `min_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-725b043d006635"></a>

### `set_max(maximum: float) → void`

[range.cpp, строка 241](../source/scene/925c0d7b4f2f7d.html#f17)

Записывает значение свойства `max_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0e5c9a7ed3773d"></a>

### `set_step(step: float) → void`

[range.cpp, строка 256](../source/scene/925c0d7b4f2f7d.html#f18)

Записывает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9c522fa073c0a8"></a>

### `set_page(pagesize: float) → void`

[range.cpp, строка 267](../source/scene/925c0d7b4f2f7d.html#f19)

Записывает значение свойства `page`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-000dffd8c2c080"></a>

### `set_as_ratio(value: float) → void`

[range.cpp, строка 301](../source/scene/925c0d7b4f2f7d.html#f25)

Записывает значение свойства `ratio`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e0feb9cdf602bb"></a>

### `set_use_rounded_values(enabled: bool) → void`

[range.cpp, строка 438](../source/scene/925c0d7b4f2f7d.html#f33)

Записывает значение свойства `rounded`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7023efe15b252a"></a>

### `is_using_rounded_values() → bool`

[range.cpp, строка 442](../source/scene/925c0d7b4f2f7d.html#f34)

Возвращает значение свойства `rounded`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa80753c664f5e"></a>

### `set_exp_ratio(enabled: bool) → void`

[range.cpp, строка 446](../source/scene/925c0d7b4f2f7d.html#f35)

Записывает значение свойства `exp_edit`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0cb9da773386d9"></a>

### `is_ratio_exp() → bool`

[range.cpp, строка 456](../source/scene/925c0d7b4f2f7d.html#f36)

Возвращает значение свойства `exp_edit`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9fa09e2f459d61"></a>

### `set_allow_greater(allow: bool) → void`

[range.cpp, строка 460](../source/scene/925c0d7b4f2f7d.html#f37)

Записывает значение свойства `allow_greater`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9b50d5fae47ff7"></a>

### `is_greater_allowed() → bool`

[range.cpp, строка 464](../source/scene/925c0d7b4f2f7d.html#f38)

Возвращает значение свойства `allow_greater`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-edc4cd78e433f3"></a>

### `set_allow_lesser(allow: bool) → void`

[range.cpp, строка 468](../source/scene/925c0d7b4f2f7d.html#f39)

Записывает значение свойства `allow_lesser`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c0b18ad5dfaf9e"></a>

### `is_lesser_allowed() → bool`

[range.cpp, строка 472](../source/scene/925c0d7b4f2f7d.html#f40)

Возвращает значение свойства `allow_lesser`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/gui/range.cpp](../source/scene/925c0d7b4f2f7d.html)
- [scene/gui/range.h](../source/scene/03a1544804d12e.html)
