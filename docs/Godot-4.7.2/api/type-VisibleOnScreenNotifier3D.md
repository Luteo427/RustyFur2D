# VisibleOnScreenNotifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/VisibleOnScreenNotifier3D.xml)

Область трехмерного пространства в форме прямоугольника, которая определяет, видна ли она на экране.

[VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md) представляет область в форме коробки в трехмерном пространстве. Когда любая часть этой области становится видимой на экране или в поле зрения [Camera3D](type-Camera3D.md), она выдаст сигнал `screen_entered`, и аналогично она выдаст сигнал `screen_exited`, когда никакая ее часть не остается видимой.
Если вы хотите, чтобы узел включался автоматически, когда эта область видна на экране, используйте [VisibleOnScreenEnabler3D](type-VisibleOnScreenEnabler3D.md).
**Примечание:** [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md) использует приблизительную эвристику, которая не учитывает стены и другие преграды, если только не используется отбраковка преград. Она также не будет работать, если `Node3D.visible` не установлен в `true`.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-43a08a0c6e8369"></a>

### `is_on_screen() → bool`

[visible_on_screen_notifier_3d.cpp, строка 72](../source/scene/8f3cd86942e973.html#f4)

Модификаторы `const`

Возвращает `true`, если ограничивающий прямоугольник находится на экране.
**Примечание:** Для оценки видимости [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md) после добавления в дерево сцены требуется один кадр, поэтому этот метод всегда будет возвращать `false` сразу после его создания.

## Свойства

<a id="entry-9ee13d8a6839d4"></a>

### `aabb`

Тип `AABB` · Запись `set_aabb` · Чтение `get_aabb` · По умолчанию `AABB(-1, -1, -1, 2, 2, 2)`

Ограничивающий прямоугольник [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md).

## Сигналы

<a id="entry-5e641613acf295"></a>

### `screen_entered()`

Вызывается, когда [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md) появляется на экране.

<a id="entry-19f07da73ca8d9"></a>

### `screen_exited()`

Вызывается, когда [VisibleOnScreenNotifier3D](type-VisibleOnScreenNotifier3D.md) покидает экран.

## Дополнительные методы в дампе Windows

<a id="entry-0e0acee0519f4f"></a>

### `set_aabb(rect: AABB) → void`

[visible_on_screen_notifier_3d.cpp, строка 57](../source/scene/8f3cd86942e973.html#f2)

Записывает значение свойства `aabb`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/3d/visible_on_screen_notifier_3d.cpp](../source/scene/8f3cd86942e973.html)
- [scene/3d/visible_on_screen_notifier_3d.h](../source/scene/2c879c55227bc3.html)
