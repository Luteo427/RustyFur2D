# ConcavePolygonShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/ConcavePolygonShape2D.xml)

Двумерная полилиния, используемая для физического столкновения.

Форма 2D-полилинии, предназначенная для использования в физике. Используется внутри [CollisionPolygon2D](type-CollisionPolygon2D.md), когда он находится в режиме `CollisionPolygon2D.BUILD_SEGMENTS`.
Будучи просто набором взаимосвязанных сегментов линий, [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) является наиболее свободно настраиваемой отдельной 2D-формой. Ее можно использовать для формирования полигонов любой природы или даже форм, которые не охватывают область. Однако [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) является *полой*, даже если взаимосвязанные сегменты линий охватывают область, что часто делает ее непригодной для физики или обнаружения.
**Примечание:** При использовании для столкновений [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) предназначен для работы со статическими узлами [CollisionShape2D](type-CollisionShape2D.md), такими как [StaticBody2D](type-StaticBody2D.md), и, скорее всего, не будет хорошо себя вести для [CharacterBody2D](type-CharacterBody2D.md) или [RigidBody2D](type-RigidBody2D.md) в режиме, отличном от Static.
**Предупреждение:** Физические тела, которые имеют небольшой размер, имеют шанс прорезать эту форму при быстром движении. Это происходит, потому что в одном кадре физическое тело может находиться «снаружи» формы, а в следующем кадре оно может оказаться «внутри» нее. [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) является полым, поэтому он не обнаружит столкновение.
**Производительность:** Из-за своей сложности [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md) является самой медленной двумерной формой столкновения для проверки столкновений. Его использование, как правило, должно быть ограничено геометрией уровня. Если полилиния замкнута, можно использовать режим `CollisionPolygon2D.BUILD_SOLIDS` [CollisionPolygon2D](type-CollisionPolygon2D.md), который разбивает многоугольник на выпуклые; инструкции см. в документации [ConvexPolygonShape2D](type-ConvexPolygonShape2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-9b207d03092214"></a>

### `segments`

Тип `PackedVector2Array` · Запись `set_segments` · Чтение `get_segments` · По умолчанию `PackedVector2Array()`

Массив точек, которые составляют сегменты линии [ConcavePolygonShape2D](type-ConcavePolygonShape2D.md). Массив (длины, делящейся на два) естественным образом делится на пары (по одной паре на каждый сегмент); каждая пара состоит из начальной точки сегмента и конечной точки сегмента.

## Дополнительные методы в дампе Windows

<a id="entry-574876ab44218a"></a>

### `set_segments(segments: PackedVector2Array) → void`

[concave_polygon_shape_2d.cpp, строка 56](../source/scene/9d2a333815c3cf.html#f1)

Записывает значение свойства `segments`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f1fb71c9a393b5"></a>

### `get_segments() → PackedVector2Array`

[concave_polygon_shape_2d.cpp, строка 61](../source/scene/9d2a333815c3cf.html#f2)

Возвращает значение свойства `segments`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/concave_polygon_shape_2d.cpp](../source/scene/9d2a333815c3cf.html)
