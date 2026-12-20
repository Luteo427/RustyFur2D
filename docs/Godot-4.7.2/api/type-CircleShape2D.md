# CircleShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CircleShape2D.xml)

2D круглая форма, используемая для физического столкновения.

Двумерная круглая форма, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape2D](type-CollisionShape2D.md).
**Производительность:** [CircleShape2D](type-CircleShape2D.md) быстро проверяет столкновения. Он быстрее, чем [RectangleShape2D](type-RectangleShape2D.md) и [CapsuleShape2D](type-CapsuleShape2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-51637eaa445c09"></a>

### `radius`

Тип `float` · Запись `set_radius` · Чтение `get_radius` · По умолчанию `10.0`

Радиус окружности.

## Дополнительные методы в дампе Windows

<a id="entry-e0b316d5ce7f30"></a>

### `set_radius(radius: float) → void`

[circle_shape_2d.cpp, строка 46](../source/scene/61ff52e32983f0.html#f2)

Записывает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b3da3fa1833972"></a>

### `get_radius() → float`

[circle_shape_2d.cpp, строка 55](../source/scene/61ff52e32983f0.html#f3)

Возвращает значение свойства `radius`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/circle_shape_2d.cpp](../source/scene/61ff52e32983f0.html)
