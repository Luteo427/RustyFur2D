# SubViewportContainer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Container](type-Container.md) → [Control](type-Control.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SubViewportContainer.xml)

Контейнер, используемый для отображения содержимого [SubViewport](type-SubViewport.md).

Контейнер, отображающий содержимое базовых дочерних узлов [SubViewport](type-SubViewport.md). Он использует объединенный размер [SubViewport](type-SubViewport.md) в качестве минимального размера, если только не включено `stretch`.
**Примечание:** Изменение `Control.scale` [SubViewportContainer](type-SubViewportContainer.md) приведет к искажению его содержимого. Чтобы изменить его визуальный размер без искажения, вместо этого отрегулируйте поля узла (если он еще не находится в контейнере).
**Примечание:** [SubViewportContainer](type-SubViewportContainer.md) пересылает уведомления о входе и выходе мыши в свои подчиненные окна просмотра.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-f569e558f03590"></a>

### `_propagate_input_event(event: InputEvent) → bool`

Модификаторы `virtual const`

Виртуальный метод, реализуемый пользователем. Если он возвращает `true`, события `event` распространяется на дочерние элементы [SubViewport](type-SubViewport.md). Распространение не происходит, если он возвращает `false`. Если функция не реализована, все события распространяются на SubViewports.

**experimental** 

## Свойства

<a id="entry-56f8355b279026"></a>

### `focus_mode`

Тип `int` · Запись `set_focus_mode` · Чтение `get_focus_mode` · Переопределяет `Control` · Перечисление `Control.FocusMode` · По умолчанию `1`

Свойство унаследовано от [Control](type-Control.md). Здесь приведено значение для SubViewportContainer.

Определяет, какие элементы управления могут быть сфокусированы. Только один элемент управления может быть сфокусирован одновременно, и сфокусированный элемент управления будет получать события клавиатуры, геймпада и мыши в `_gui_input`. Используйте `get_focus_mode_with_override`, чтобы определить, может ли элемент управления захватить фокус, поскольку `focus_behavior_recursive` также влияет на него. См. также `grab_focus`.

<a id="entry-a7b8af132a54b8"></a>

### `mouse_target`

Тип `bool` · Запись `set_mouse_target` · Чтение `is_mouse_target_enabled` · По умолчанию `false`

Настройте, должны ли [SubViewportContainer](type-SubViewportContainer.md) или в качестве альтернативы, узлы [Control](type-Control.md) его дочерних элементов [SubViewport](type-SubViewport.md), быть доступны в качестве целей для функций, связанных с мышью, таких как определение цели перетаскивания в операциях перетаскивания или формы курсора наведенного узла [Control](type-Control.md).
Если `false`, то узлы [Control](type-Control.md) внутри его дочерних элементов [SubViewport](type-SubViewport.md) считаются целями.
Если `true`, то сам [SubViewportContainer](type-SubViewportContainer.md) будет считаться целью.

<a id="entry-dc0ee3cd73aa3a"></a>

### `stretch`

Тип `bool` · Запись `set_stretch` · Чтение `is_stretch_enabled` · По умолчанию `false`

Если `true`, размер sub-viewport будет автоматически изменен до размера элемента управления.
**Примечание:** Если `true`, это запретит изменять `SubViewport.size` его дочерних элементов вручную.

<a id="entry-72b46bcfb0e039"></a>

### `stretch_shrink`

Тип `int` · Запись `set_stretch_shrink` · Чтение `get_stretch_shrink` · По умолчанию `1`

Делит эффективное разрешение sub-viewport на это значение, сохраняя его масштаб. Это можно использовать для ускорения рендеринга.
Например, подокно просмотра 1280×720 с `stretch_shrink`, установленным на `2`, будет отображаться с разрешением 640×360, занимая тот же размер в контейнере.
**Примечание:** `stretch` должно быть `true`, чтобы это свойство работало.

## Дополнительные методы в дампе Windows

<a id="entry-06ce854bfc179f"></a>

### `set_stretch(enable: bool) → void`

[subviewport_container.cpp, строка 55](../source/scene/e2e6155dbd2a11.html#f1)

Записывает значение свойства `stretch`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7dae2c1912c9e2"></a>

### `is_stretch_enabled() → bool`

[subviewport_container.cpp, строка 67](../source/scene/e2e6155dbd2a11.html#f2)

Возвращает значение свойства `stretch`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-714f3589b792d5"></a>

### `set_stretch_shrink(amount: int) → void`

[subviewport_container.cpp, строка 71](../source/scene/e2e6155dbd2a11.html#f3)

Записывает значение свойства `stretch_shrink`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-079235af1260b8"></a>

### `get_stretch_shrink() → int`

[subviewport_container.cpp, строка 99](../source/scene/e2e6155dbd2a11.html#f5)

Возвращает значение свойства `stretch_shrink`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-94f81297192e2a"></a>

### `set_mouse_target(amount: bool) → void`

[subviewport_container.cpp, строка 250](../source/scene/e2e6155dbd2a11.html#f16)

Записывает значение свойства `mouse_target`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0afdf8c05b5f72"></a>

### `is_mouse_target_enabled() → bool`

[subviewport_container.cpp, строка 254](../source/scene/e2e6155dbd2a11.html#f17)

Возвращает значение свойства `mouse_target`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/gui/subviewport_container.cpp](../source/scene/e2e6155dbd2a11.html)
