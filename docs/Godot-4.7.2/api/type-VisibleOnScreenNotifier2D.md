# VisibleOnScreenNotifier2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VisibleOnScreenNotifier2D.xml)

Прямоугольная область двумерного пространства, которая определяет, видна ли она на экране.

[VisibleOnScreenNotifier2D](type-VisibleOnScreenNotifier2D.md) представляет собой прямоугольную область двумерного пространства. Когда любая часть этой области становится видимой на экране или в области просмотра, она выдаст сигнал `screen_entered`, и аналогично она выдаст сигнал `screen_exited`, когда никакая ее часть не останется видимой.
Если вы хотите, чтобы узел включался автоматически, когда эта область видна на экране, используйте [VisibleOnScreenEnabler2D](type-VisibleOnScreenEnabler2D.md).
**Примечание:** [VisibleOnScreenNotifier2D](type-VisibleOnScreenNotifier2D.md) использует код отбраковки рендеринга, чтобы определить, видна ли она на экране, поэтому она не будет работать, если `CanvasItem.visible` не установлен в `true`.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)

## Методы

<a id="entry-43a08a0c6e8369"></a>

### `is_on_screen() → bool`

[visible_on_screen_notifier_2d.cpp, строка 129](../source/scene/5e78685505597d.html#f12)

Модификаторы `const`

Если `true`, ограничивающий прямоугольник находится на экране.
**Примечание:** Для определения видимости [VisibleOnScreenNotifier2D](type-VisibleOnScreenNotifier2D.md) после добавления в дерево сцены требуется один кадр, поэтому этот метод всегда будет возвращать `false` сразу после его создания, перед проходом отрисовки.

## Свойства

<a id="entry-19a74bf772bc98"></a>

### `rect`

Тип `Rect2` · Запись `set_rect` · Чтение `get_rect` · По умолчанию `Rect2(-10, -10, 20, 20)`

Ограничивающий прямоугольник VisibleOnScreenNotifier2D.

<a id="entry-42ee4d13f2a600"></a>

### `show_rect`

Тип `bool` · Запись `set_show_rect` · Чтение `is_showing_rect` · По умолчанию `true`

Если `true`, показывает область прямоугольника `rect` в редакторе с полупрозрачной пурпурной заливкой. В отличие от изменения видимости VisibleOnScreenNotifier2D, это не влияет на обнаружение отбраковки экрана.

## Сигналы

<a id="entry-5e641613acf295"></a>

### `screen_entered()`

Вызывается, когда VisibleOnScreenNotifier2D появляется на экране.

<a id="entry-19f07da73ca8d9"></a>

### `screen_exited()`

Вызывается, когда VisibleOnScreenNotifier2D покидает экран.

## Дополнительные методы в дампе Windows

<a id="entry-a95f820fefd79a"></a>

### `set_rect(rect: Rect2) → void`

[visible_on_screen_notifier_2d.cpp, строка 85](../source/scene/5e78685505597d.html#f7)

Записывает значение свойства `rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80e81a5471ea98"></a>

### `get_rect() → Rect2`

[visible_on_screen_notifier_2d.cpp, строка 93](../source/scene/5e78685505597d.html#f8)

Возвращает значение свойства `rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-65bf8bac9c2d4c"></a>

### `set_show_rect(show_rect: bool) → void`

[visible_on_screen_notifier_2d.cpp, строка 97](../source/scene/5e78685505597d.html#f9)

Записывает значение свойства `show_rect`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e55b98efdcc15"></a>

### `is_showing_rect() → bool`

[visible_on_screen_notifier_2d.cpp, строка 105](../source/scene/5e78685505597d.html#f10)

Возвращает значение свойства `show_rect`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/visible_on_screen_notifier_2d.cpp](../source/scene/5e78685505597d.html)
- [scene/2d/visible_on_screen_notifier_2d.h](../source/scene/c956493665f70b.html)
