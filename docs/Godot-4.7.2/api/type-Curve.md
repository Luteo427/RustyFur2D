# Curve

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Curve.xml)

Математическая кривая.

Этот ресурс описывает математическую кривую, определяя набор точек и касательных в каждой точке. По умолчанию он находится в диапазоне между `0` и `1` по осям X и Y, но эти диапазоны можно изменить.
Обратите внимание, что многие ресурсы и узлы предполагают, что им заданы *единичные кривые*. Единичная кривая — это кривая, область определения (ось X) которой находится между `0` и `1`. Некоторые примеры использования единичной кривой: `CPUParticles2D.angle_curve` и `Line2D.width_curve`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-40400a606d012e"></a>

### `add_point(position: Vector2, left_tangent: float = 0, right_tangent: float = 0, left_mode: int = 0, right_mode: int = 0) → int`

[curve.cpp, строка 115](../source/scene/59e6aa6d9ded67.html#f3)

Аргумент `left_mode` · Перечисление `Curve.TangentMode`

Аргумент `right_mode` · Перечисление `Curve.TangentMode`

Добавляет точку к кривой. Для каждой стороны, если `*_mode` равно `TANGENT_LINEAR`, угол `*_tangent` (в градусах) использует наклон кривой на полпути к соседней точке. Позволяет настраивать назначения угла `*_tangent`, если `*_mode` равно `TANGENT_FREE`.

<a id="entry-2c97df1031c4fc"></a>

### `bake() → void`

[curve.cpp, строка 524](../source/scene/59e6aa6d9ded67.html#f36)

Пересчитывает запеченный кэш точек для кривой.

<a id="entry-349fef6f2e6ee6"></a>

### `clean_dupes() → void`

[curve.cpp, строка 157](../source/scene/59e6aa6d9ded67.html#f6)

Удаляет дублирующиеся точки, т. е. точки, которые находятся на расстоянии менее 0,00001 единицы (значение эпсилон двигателя) от своего соседа на кривой.

<a id="entry-28d8a47e960019"></a>

### `clear_points() → void`

[curve.cpp, строка 251](../source/scene/59e6aa6d9ded67.html#f18)

Удаляет все точки из кривой.

<a id="entry-ad759aa95822fe"></a>

### `get_domain_range() → float`

[curve.h, строка 113](../source/scene/6cb926e0ad87e4.html#f8)

Модификаторы `const`

Возвращает разницу между `min_domain` и `max_domain`.

<a id="entry-71b00ec09f6077"></a>

### `get_point_left_mode(index: int) → int`

[curve.cpp, строка 222](../source/scene/59e6aa6d9ded67.html#f13)

Модификаторы `const`

Перечисление результата `Curve.TangentMode`

Возвращает левый `TangentMode` для точки с `index`.

<a id="entry-90ac236c18df06"></a>

### `get_point_left_tangent(index: int) → float`

[curve.cpp, строка 212](../source/scene/59e6aa6d9ded67.html#f11)

Модификаторы `const`

Возвращает левый угол касательной (в градусах) для точки с `index`.

<a id="entry-4f0d881727e0f6"></a>

### `get_point_position(index: int) → Vector2`

[curve.cpp, строка 281](../source/scene/59e6aa6d9ded67.html#f21)

Модификаторы `const`

Возвращает координаты кривой для точки с `index`.

<a id="entry-f41b3144a7fa29"></a>

### `get_point_right_mode(index: int) → int`

[curve.cpp, строка 227](../source/scene/59e6aa6d9ded67.html#f14)

Модификаторы `const`

Перечисление результата `Curve.TangentMode`

Возвращает правильный `TangentMode` для точки с `index`.

<a id="entry-a8fd6ceaf29a7f"></a>

### `get_point_right_tangent(index: int) → float`

[curve.cpp, строка 217](../source/scene/59e6aa6d9ded67.html#f12)

Модификаторы `const`

Возвращает угол прямого тангенса (в градусах) для точки с `index`.

<a id="entry-0ddec4f645ab9d"></a>

### `get_value_range() → float`

[curve.h, строка 107](../source/scene/6cb926e0ad87e4.html#f5)

Модификаторы `const`

Возвращает разницу между `min_value`] и `max_value`.

<a id="entry-a20db65149d007"></a>

### `remove_point(index: int) → void`

[curve.cpp, строка 246](../source/scene/59e6aa6d9ded67.html#f17)

Удаляет точку с `index` из кривой.

<a id="entry-cc119c8d158065"></a>

### `sample(offset: float) → float`

[curve.cpp, строка 391](../source/scene/59e6aa6d9ded67.html#f30)

Модификаторы `const`

Возвращает значение Y для точки, которая будет находиться в позиции X `offset` вдоль кривой.

<a id="entry-c73a862d670e4a"></a>

### `sample_baked(offset: float) → float`

[curve.cpp, строка 554](../source/scene/59e6aa6d9ded67.html#f39)

Модификаторы `const`

Возвращает значение Y для точки, которая будет существовать в позиции X `offset` вдоль кривой, используя запеченный кэш. Запекает точки кривой, если они еще не запечены.

<a id="entry-8446cc5fe32bd2"></a>

### `set_point_left_mode(index: int, mode: int) → void`

[curve.cpp, строка 188](../source/scene/59e6aa6d9ded67.html#f9)

Аргумент `mode` · Перечисление `Curve.TangentMode`

Устанавливает левый `TangentMode` для точки с `index` в `mode`.

<a id="entry-e427c53821d39e"></a>

### `set_point_left_tangent(index: int, tangent: float) → void`

[curve.cpp, строка 174](../source/scene/59e6aa6d9ded67.html#f7)

Устанавливает левый угол касательной для точки с `index` на `tangent`.

<a id="entry-8342977a593b43"></a>

### `set_point_offset(index: int, offset: float) → int`

[curve.cpp, строка 268](../source/scene/59e6aa6d9ded67.html#f20)

Применяет горизонтальное положение `offset` точке с индексом `index`.

<a id="entry-b90fd20766e375"></a>

### `set_point_right_mode(index: int, mode: int) → void`

[curve.cpp, строка 200](../source/scene/59e6aa6d9ded67.html#f10)

Аргумент `mode` · Перечисление `Curve.TangentMode`

Устанавливает правильный `TangentMode` для точки с `index` в `mode`.

<a id="entry-b1abcec337db22"></a>

### `set_point_right_tangent(index: int, tangent: float) → void`

[curve.cpp, строка 181](../source/scene/59e6aa6d9ded67.html#f8)

Устанавливает прямой угол касательной для точки с `index` на `tangent`.

<a id="entry-34a2097729223a"></a>

### `set_point_value(index: int, y: float) → void`

[curve.cpp, строка 261](../source/scene/59e6aa6d9ded67.html#f19)

Присваивает вертикальное положение `y` точке с `index`.

## Свойства

<a id="entry-2ad4b494f8f6e4"></a>

### `bake_resolution`

Тип `int` · Запись `set_bake_resolution` · Чтение `get_bake_resolution` · По умолчанию `100`

Количество точек, включаемых в запеченные (т.е. кэшированные) данные кривой.

<a id="entry-972acfde24eaac"></a>

### `max_domain`

Тип `float` · Запись `set_max_domain` · Чтение `get_max_domain` · По умолчанию `1.0`

Максимальный домен (координата x), который может иметь точка.

<a id="entry-d6e67f05024916"></a>

### `max_value`

Тип `float` · Запись `set_max_value` · Чтение `get_max_value` · По умолчанию `1.0`

Максимальное значение (координата Y), которое могут иметь точки. Касательные могут вызывать более высокие значения между точками.

<a id="entry-d85d18a9ea2da7"></a>

### `min_domain`

Тип `float` · Запись `set_min_domain` · Чтение `get_min_domain` · По умолчанию `0.0`

Минимальная область (координата x), которую могут иметь точки.

<a id="entry-287985a09ab7fc"></a>

### `min_value`

Тип `float` · Запись `set_min_value` · Чтение `get_min_value` · По умолчанию `0.0`

Минимальное значение (координата Y), которое могут иметь точки. Касательные могут вызывать более низкие значения между точками.

<a id="entry-59aa5d7598e64c"></a>

### `point_count`

Тип `int` · Запись `set_point_count` · Чтение `get_point_count` · По умолчанию `0`

Количество точек, описывающих кривую.

<a id="entry-5a3f51281ca0a5"></a>

### `point_{index}/left_mode`

Тип `int` · По умолчанию `0`

Левый `TangentMode` для точки по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. point_count - 1`.

<a id="entry-a68988b0e35e63"></a>

### `point_{index}/left_tangent`

Тип `float` · По умолчанию `0.0`

Левый касательный угол (в градусах) для точки с индексом `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. point_count - 1`.

<a id="entry-4feac186af144c"></a>

### `point_{index}/position`

Тип `Vector2` · По умолчанию `Vector2(0, 0)`

Положение точки по `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. point_count - 1`.

<a id="entry-f2064b3d951cc3"></a>

### `point_{index}/right_mode`

Тип `int` · По умолчанию `0`

Правый `TangentMode` для точки по адресу `index`.
**Примечание:** `index` — это значение в диапазоне `0 .. point_count - 1`.

<a id="entry-42d3e3c2cf545b"></a>

### `point_{index}/right_tangent`

Тип `float` · По умолчанию `0.0`

Правый касательный угол (в градусах) для точки с индексом `index`.
**Примечание:** `index` — это значение в диапазоне от `0 .. point_count - 1`.

## Сигналы

<a id="entry-822e252f52b18b"></a>

### `domain_changed()`

Вызывается при изменении `max_domain` или `min_domain`.

<a id="entry-6ce7135303841c"></a>

### `range_changed()`

Выдается при изменении `max_value` или `min_value`.

## Константы и перечисления

<a id="entry-ef458e6a41d989"></a>

### `TANGENT_FREE`

Значение `0` · Перечисление `TangentMode`

Касательная по эту сторону точки определяется пользователем.

<a id="entry-8751ecda8ee220"></a>

### `TANGENT_LINEAR`

Значение `1` · Перечисление `TangentMode`

Кривая вычисляет касательную по эту сторону от точки как наклон на полпути к соседней точке.

<a id="entry-9f27439fe44dda"></a>

### `TANGENT_MODE_COUNT`

Значение `2` · Перечисление `TangentMode`

Общее количество доступных касательных мод.

## Дополнительные методы в дампе Windows

<a id="entry-02bc39f84e2c30"></a>

### `get_point_count() → int`

[curve.h, строка 78](../source/scene/6cb926e0ad87e4.html#f2)

Возвращает значение свойства `point_count`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-418863873c3759"></a>

### `set_point_count(count: int) → void`

[curve.cpp, строка 45](../source/scene/59e6aa6d9ded67.html#f1)

Записывает значение свойства `point_count`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-03cd916a457aeb"></a>

### `get_min_value() → float`

[curve.h, строка 103](../source/scene/6cb926e0ad87e4.html#f3)

Возвращает значение свойства `min_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c736bd90d008c3"></a>

### `set_min_value(min: float) → void`

[curve.cpp, строка 349](../source/scene/59e6aa6d9ded67.html#f26)

Записывает значение свойства `min_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-251a7e2104f0a3"></a>

### `get_max_value() → float`

[curve.h, строка 105](../source/scene/6cb926e0ad87e4.html#f4)

Возвращает значение свойства `max_value`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-67d42378396fb8"></a>

### `set_max_value(max: float) → void`

[curve.cpp, строка 359](../source/scene/59e6aa6d9ded67.html#f27)

Записывает значение свойства `max_value`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a98b6d88cd8e74"></a>

### `get_min_domain() → float`

[curve.h, строка 109](../source/scene/6cb926e0ad87e4.html#f6)

Возвращает значение свойства `min_domain`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5fedf31e82c37b"></a>

### `set_min_domain(min: float) → void`

[curve.cpp, строка 369](../source/scene/59e6aa6d9ded67.html#f28)

Записывает значение свойства `min_domain`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-215ac15303dd04"></a>

### `get_max_domain() → float`

[curve.h, строка 111](../source/scene/6cb926e0ad87e4.html#f7)

Возвращает значение свойства `max_domain`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e2c1aaf374f944"></a>

### `set_max_domain(max: float) → void`

[curve.cpp, строка 380](../source/scene/59e6aa6d9ded67.html#f29)

Записывает значение свойства `max_domain`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3d58544fbc1361"></a>

### `get_bake_resolution() → int`

[curve.h, строка 140](../source/scene/6cb926e0ad87e4.html#f9)

Возвращает значение свойства `bake_resolution`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5e32f90e3331bc"></a>

### `set_bake_resolution(resolution: int) → void`

[curve.cpp, строка 547](../source/scene/59e6aa6d9ded67.html#f38)

Записывает значение свойства `bake_resolution`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/curve.cpp](../source/scene/59e6aa6d9ded67.html)
- [scene/resources/curve.h](../source/scene/6cb926e0ad87e4.html)
