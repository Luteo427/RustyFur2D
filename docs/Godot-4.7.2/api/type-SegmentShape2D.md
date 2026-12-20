# SegmentShape2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Shape2D](type-Shape2D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SegmentShape2D.xml)

Форма 2D сегмента двухмерной линии, используемая для физического столкновения.

Форма сегмента 2D-линии, предназначенная для использования в физике. Обычно используется для предоставления формы для [CollisionShape2D](type-CollisionShape2D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-5319f012702580"></a>

### `a`

Тип `Vector2` · Запись `set_a` · Чтение `get_a` · По умолчанию `Vector2(0, 0)`

Первая точка сегмента.

<a id="entry-6d245be06a5936"></a>

### `b`

Тип `Vector2` · Запись `set_b` · Чтение `get_b` · По умолчанию `Vector2(0, 10)`

Положение второй точки сегмента.

## Дополнительные методы в дампе Windows

<a id="entry-1627af7f8ef642"></a>

### `set_a(a: Vector2) → void`

[segment_shape_2d.cpp, строка 51](../source/scene/35e1d8f559c901.html#f2)

Записывает значение свойства `a`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-847c7211962927"></a>

### `get_a() → Vector2`

[segment_shape_2d.cpp, строка 59](../source/scene/35e1d8f559c901.html#f3)

Возвращает значение свойства `a`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0363d6bec5a519"></a>

### `set_b(b: Vector2) → void`

[segment_shape_2d.cpp, строка 63](../source/scene/35e1d8f559c901.html#f4)

Записывает значение свойства `b`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b08f31b151bf81"></a>

### `get_b() → Vector2`

[segment_shape_2d.cpp, строка 71](../source/scene/35e1d8f559c901.html#f5)

Возвращает значение свойства `b`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/segment_shape_2d.cpp](../source/scene/35e1d8f559c901.html)
