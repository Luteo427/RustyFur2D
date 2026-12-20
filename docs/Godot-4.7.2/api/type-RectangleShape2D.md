# RectangleShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RectangleShape2D.xml)

Двумерная прямоугольная форма, используемая для физического столкновения.

Форма 2D-прямоугольника, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape2D](type-CollisionShape2D.md).
**Производительность:** [RectangleShape2D](type-RectangleShape2D.md) быстро проверяет столкновения. Он быстрее, чем [CapsuleShape2D](type-CapsuleShape2D.md), но медленнее, чем [CircleShape2D](type-CircleShape2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [2D Pong Demo](https://godotengine.org/asset-library/asset/2728)
- [2D Kinematic Character Demo](https://godotengine.org/asset-library/asset/2719)

## Свойства

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector2(20, 20)`

Ширина и высота прямоугольника.

## Дополнительные методы в дампе Windows

<a id="entry-cd9b5d090621dc"></a>

### `set_size(size: Vector2) → void`

[rectangle_shape_2d.cpp, строка 61](../source/scene/1b86b0215d0c39.html#f3)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a6aa39f0f65aba"></a>

### `get_size() → Vector2`

[rectangle_shape_2d.cpp, строка 70](../source/scene/1b86b0215d0c39.html#f4)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/rectangle_shape_2d.cpp](../source/scene/1b86b0215d0c39.html)
