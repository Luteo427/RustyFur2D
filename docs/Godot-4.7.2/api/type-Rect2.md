# Rect2

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Rect2.xml)

Двумерная ограничивающая рамка, выровненная по осям, с использованием координат с плавающей точкой.

Встроенный тип [Variant](type-Variant.md) [Rect2](type-Rect2.md) представляет собой выровненный по осям прямоугольник в 2D-пространстве. Он определяется его `position` и `size`, которые являются [Vector2](type-Vector2.md). Он часто используется для быстрых тестов на перекрытие (см. `intersects`). Хотя сам [Rect2](type-Rect2.md) выровнен по осям, его можно объединить с [Transform2D](type-Transform2D.md) для представления повернутого или наклоненного прямоугольника.
Для целочисленных координат используйте [Rect2i](type-Rect2i.md). 3D-эквивалент [Rect2](type-Rect2.md) — [AABB](type-AABB.md).
**Примечание:** Отрицательные значения для `size` не поддерживаются. При отрицательном размере большинство методов [Rect2](type-Rect2.md) работают неправильно. Используйте `abs`, чтобы получить эквивалентный [Rect2](type-Rect2.md) с неотрицательным размером.
**Примечание:** В булевом контексте [Rect2](type-Rect2.md) оценивается как `false`, если и `position`, и `size` равны нулю (равны `Vector2.ZERO`). В противном случае он всегда оценивается как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)
- [Advanced vector math](../manual/tutorials/math/vectors_advanced.html)

## Методы

<a id="entry-99a778b945f6aa"></a>

### `abs() → Rect2`

[rect2.h, строка 281](../source/core/8c87995d798549.html#f24)

Модификаторы `const`

Возвращает [Rect2](type-Rect2.md), эквивалентный данному прямоугольнику, с измененной шириной и высотой, которые стали неотрицательными значениями, и с `position`, являющейся верхним левым углом прямоугольника.



```gdscript
var rect = Rect2(25, 25, -100, -50)
var absolute = rect.abs() # абсолютный — Rect2(-75, -25, 100, 50)
```




```csharp
var rect = new Rect2(25, 25, -100, -50);
var absolute = rect.Abs(); // абсолютный — Rect2(-75, -25, 100, 50)
```



**Примечание:** Рекомендуется использовать этот метод, когда `size` отрицательный, так как большинство других методов в Godot предполагают, что `position` — это верхний левый угол, а `end` — нижний правый угол.

<a id="entry-a0cfb982658030"></a>

### `encloses(b: Rect2) → bool`

[rect2.h, строка 132](../source/core/8c87995d798549.html#f8)

Модификаторы `const`

Возвращает `true`, если этот прямоугольник *полностью* охватывает прямоугольник `b`.

<a id="entry-db304f7b30e07f"></a>

### `expand(to: Vector2) → Rect2`

[rect2.h, строка 248](../source/core/8c87995d798549.html#f22)

Модификаторы `const`

Возвращает копию этого прямоугольника, расширенную для выравнивания краев с заданной точкой `to`, если это необходимо.



```gdscript
var rect = Rect2(0, 0, 5, 2)

rect = rect.expand(Vector2(10, 0)) # прямоугольник равен Rect2(0, 0, 10, 2)
rect = rect.expand(Vector2(-5, 5)) # прямоугольник равен Rect2(-5, 0, 15, 5)
```




```csharp
var rect = new Rect2(0, 0, 5, 2);

rect = rect.Expand(new Vector2(10, 0)); // прямоугольник равен Rect2(0, 0, 10, 2)
rect = rect.Expand(new Vector2(-5, 5)); // прямоугольник равен Rect2(-5, 0, 15, 5)
```

<a id="entry-2a6a63814d91d3"></a>

### `get_area() → float`

[rect2.h, строка 50](../source/core/8c87995d798549.html#f4)

Модификаторы `const`

Возвращает площадь прямоугольника. Это эквивалентно `size.x * size.y`. См. также `has_area`.

<a id="entry-1aba96df564aa1"></a>

### `get_center() → Vector2`

[rect2.h, строка 52](../source/core/8c87995d798549.html#f5)

Модификаторы `const`

Возвращает центральную точку прямоугольника. Это то же самое, что `position + (size / 2.0)`.

<a id="entry-72db47fd9d7d62"></a>

### `get_support(direction: Vector2) → Vector2`

[rect2.h, строка 289](../source/core/8c87995d798549.html#f26)

Модификаторы `const`

Возвращает позицию вершины этого прямоугольника, которая является самой дальней в заданном направлении. Эта точка обычно известна как опорная точка в алгоритмах обнаружения столкновений.

<a id="entry-98fc324215cb47"></a>

### `grow(amount: float) → Rect2`

[rect2.h, строка 212](../source/core/8c87995d798549.html#f17)

Модификаторы `const`

Возвращает копию этого прямоугольника, расширенного со всех сторон на заданный `amount`. Отрицательное `amount` вместо этого сжимает прямоугольник. См. также `grow_individual` и `grow_side`.



```gdscript
var a = Rect2(4, 4, 8, 8).grow(4) # а — это Rect2(0, 0, 16, 16)
var b = Rect2(0, 0, 8, 4).grow(2) # b — это Rect2(-2, -2, 12, 8)
```




```csharp
var a = new Rect2(4, 4, 8, 8).Grow(4); // а — это Rect2(0, 0, 16, 16)
var b = new Rect2(0, 0, 8, 4).Grow(2); // b — это Rect2(-2, -2, 12, 8)
```

<a id="entry-914d5fa31217be"></a>

### `grow_individual(left: float, top: float, right: float, bottom: float) → Rect2`

[rect2.h, строка 238](../source/core/8c87995d798549.html#f21)

Модификаторы `const`

Возвращает копию этого прямоугольника со сторонами `left`, `top`, `right` и `bottom`, расширенными на заданные значения. Отрицательные значения вместо этого сжимают стороны. См. также `grow` и `grow_side`.

<a id="entry-8de6a17b96df4d"></a>

### `grow_side(side: int, amount: float) → Rect2`

[rect2.h, строка 225](../source/core/8c87995d798549.html#f19)

Модификаторы `const`

Возвращает копию этого прямоугольника с его `side`, расширенным на заданное `amount` (см. константы `Side`). Отрицательное `amount` вместо этого сжимает прямоугольник. См. также `grow` и `grow_individual`.

<a id="entry-629e1144294ed3"></a>

### `has_area() → bool`

[rect2.h, строка 143](../source/core/8c87995d798549.html#f9)

Модификаторы `const`

Возвращает `true`, если этот прямоугольник имеет положительную ширину и высоту. См. также `get_area`.

<a id="entry-1326be901720b9"></a>

### `has_point(point: Vector2) → bool`

[rect2.h, строка 182](../source/core/8c87995d798549.html#f12)

Модификаторы `const`

Возвращает `true`, если прямоугольник содержит заданный `point`. По соглашению, точки на правом и нижнем краях **не** включены.
**Примечание:** Этот метод ненадежен для [Rect2](type-Rect2.md) с *отрицательным* `size`. Сначала используйте `abs`, чтобы получить допустимый прямоугольник.

<a id="entry-dc27bfaeb09d44"></a>

### `intersection(b: Rect2) → Rect2`

[rect2.h, строка 148](../source/core/8c87995d798549.html#f10)

Модификаторы `const`

Возвращает пересечение между этим прямоугольником и `b`. Если прямоугольники не пересекаются, возвращает пустой [Rect2](type-Rect2.md).



```gdscript
var rect1 = Rect2(0, 0, 5, 10)
var rect2 = Rect2(2, 0, 8, 4)

var a = rect1.intersection(rect2) #а — это Rect2(2, 0, 3, 4)
```




```csharp
var rect1 = new Rect2(0, 0, 5, 10);
var rect2 = new Rect2(2, 0, 8, 4);

var a = rect1.Intersection(rect2); // а — это Rect2(2, 0, 3, 4)
```



**Примечание:** Если вам нужно только узнать, перекрываются ли два прямоугольника, используйте вместо этого `intersects`.

<a id="entry-7027ae961ab845"></a>

### `intersects(b: Rect2, include_borders: bool = false) → bool`

[rect2.h, строка 54](../source/core/8c87995d798549.html#f6)

Модификаторы `const`

Возвращает `true`, если этот прямоугольник перекрывается с прямоугольником `b`. Края обоих прямоугольников исключаются, если только `include_borders` не равен `true`.

<a id="entry-861a82a487093e"></a>

### `is_equal_approx(rect: Rect2) → bool`

[rect2.cpp, строка 37](../source/core/fcbb1f1e3ca698.html#f0)

Модификаторы `const`

Возвращает `true`, если этот прямоугольник и `rect` приблизительно равны, вызывая `Vector2.is_equal_approx` для `position` и `size`.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[rect2.cpp, строка 45](../source/core/fcbb1f1e3ca698.html#f2)

Модификаторы `const`

Возвращает `true`, если значения этого прямоугольника конечны, вызывая `Vector2.is_finite` для `position` и `size`.

<a id="entry-e4b98f12d3f3ca"></a>

### `merge(b: Rect2) → Rect2`

[rect2.h, строка 165](../source/core/8c87995d798549.html#f11)

Модификаторы `const`

Возвращает [Rect2](type-Rect2.md), который охватывает этот прямоугольник и `b` по краям. См. также `encloses`.

## Конструкторы

<a id="entry-89493f65392386"></a>

### `Rect2() → Rect2`

[rect2.h, строка 374](../source/core/8c87995d798549.html#f32) · [rect2.h, строка 378](../source/core/8c87995d798549.html#f33) · [Rect2.cs, строка 373](../source/modules/f3b3fa28ccaa23.html#f14) · [Rect2.cs, строка 385](../source/modules/f3b3fa28ccaa23.html#f15) · [Rect2.cs, строка 397](../source/modules/f3b3fa28ccaa23.html#f16) · [Rect2.cs, строка 410](../source/modules/f3b3fa28ccaa23.html#f17)

Создает [Rect2](type-Rect2.md) с его `position` и `size`, установленными на `Vector2.ZERO`.

<a id="entry-0a1cdbcd62eff2"></a>

### `Rect2(from: Rect2) → Rect2`

[rect2.h, строка 374](../source/core/8c87995d798549.html#f32) · [rect2.h, строка 378](../source/core/8c87995d798549.html#f33) · [Rect2.cs, строка 373](../source/modules/f3b3fa28ccaa23.html#f14) · [Rect2.cs, строка 385](../source/modules/f3b3fa28ccaa23.html#f15) · [Rect2.cs, строка 397](../source/modules/f3b3fa28ccaa23.html#f16) · [Rect2.cs, строка 410](../source/modules/f3b3fa28ccaa23.html#f17)

Создает [Rect2](type-Rect2.md) как копию заданного [Rect2](type-Rect2.md).

<a id="entry-c23b02082b3384"></a>

### `Rect2(from: Rect2i) → Rect2`

[rect2.h, строка 374](../source/core/8c87995d798549.html#f32) · [rect2.h, строка 378](../source/core/8c87995d798549.html#f33) · [Rect2.cs, строка 373](../source/modules/f3b3fa28ccaa23.html#f14) · [Rect2.cs, строка 385](../source/modules/f3b3fa28ccaa23.html#f15) · [Rect2.cs, строка 397](../source/modules/f3b3fa28ccaa23.html#f16) · [Rect2.cs, строка 410](../source/modules/f3b3fa28ccaa23.html#f17)

Создает [Rect2](type-Rect2.md) из [Rect2i](type-Rect2i.md).

<a id="entry-27447fffc7f510"></a>

### `Rect2(position: Vector2, size: Vector2) → Rect2`

[rect2.h, строка 374](../source/core/8c87995d798549.html#f32) · [rect2.h, строка 378](../source/core/8c87995d798549.html#f33) · [Rect2.cs, строка 373](../source/modules/f3b3fa28ccaa23.html#f14) · [Rect2.cs, строка 385](../source/modules/f3b3fa28ccaa23.html#f15) · [Rect2.cs, строка 397](../source/modules/f3b3fa28ccaa23.html#f16) · [Rect2.cs, строка 410](../source/modules/f3b3fa28ccaa23.html#f17)

Создает [Rect2](type-Rect2.md) по `position` и `size`.

<a id="entry-03f43b83c4f956"></a>

### `Rect2(x: float, y: float, width: float, height: float) → Rect2`

[rect2.h, строка 374](../source/core/8c87995d798549.html#f32) · [rect2.h, строка 378](../source/core/8c87995d798549.html#f33) · [Rect2.cs, строка 373](../source/modules/f3b3fa28ccaa23.html#f14) · [Rect2.cs, строка 385](../source/modules/f3b3fa28ccaa23.html#f15) · [Rect2.cs, строка 397](../source/modules/f3b3fa28ccaa23.html#f16) · [Rect2.cs, строка 410](../source/modules/f3b3fa28ccaa23.html#f17)

Создает [Rect2](type-Rect2.md), устанавливая его `position` на (`x`, `y`), а его `size` на (`width`, `height`).

## Операторы

<a id="entry-de57007592596b"></a>

### `operator !=(right: Rect2) → bool`

Возвращает `true`, если `position` или `size` обоих прямоугольников не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

<a id="entry-3e6a4d1bae4039"></a>

### `operator *(right: Transform2D) → Rect2`

Обратно преобразует (умножает) [Rect2](type-Rect2.md) на заданную матрицу преобразования [Transform2D](type-Transform2D.md), при условии, что базис преобразования ортонормален (т. е. поворот/отражение хороши, масштабирование/перекос — нет).
`rect * transform` эквивалентно `transform.inverse() * rect`. См. `Transform2D.inverse`.
Для преобразования с помощью обратного аффинного преобразования (например, с масштабированием) вместо этого можно использовать `transform.affine_inverse() * rect`. См. `Transform2D.affine_inverse`.

<a id="entry-4707af55688887"></a>

### `operator ==(right: Rect2) → bool`

Возвращает `true`, если `position` и `size` прямоугольников в точности равны соответственно.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

## Свойства

<a id="entry-824e7b7789063a"></a>

### `end`

Тип `Vector2` · По умолчанию `Vector2(0, 0)`

Конечная точка. Обычно это нижний правый угол прямоугольника, и эквивалентно `position + size`. Установка этой точки влияет на `size`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2` · По умолчанию `Vector2(0, 0)`

Начальная точка. Обычно это верхний левый угол прямоугольника.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2` · По умолчанию `Vector2(0, 0)`

Ширина и высота прямоугольника, начиная с `position`. Установка этого значения также влияет на точку `end`.
**Примечание:** Рекомендуется устанавливать ширину и высоту на неотрицательные значения, так как большинство методов в Godot предполагают, что `position` — это верхний левый угол, а `end` — это нижний правый угол. Чтобы получить эквивалентный прямоугольник с неотрицательным размером, используйте `abs`.

## Реализация в исходниках

- [core/math/rect2.cpp](../source/core/fcbb1f1e3ca698.html)
- [core/math/rect2.h](../source/core/8c87995d798549.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Rect2 == Variant → bool`
- `Rect2 != Variant → bool`
- `Rect2 not  → bool`
- `Rect2 == Rect2 → bool`
- `Rect2 != Rect2 → bool`
- `Rect2 * Transform2D → Rect2`
- `Rect2 in Dictionary → bool`
- `Rect2 in Array → bool`
- Конструктор ABI №0 · `Rect2()`
- Конструктор ABI №1 · `Rect2(from: Rect2)`
- Конструктор ABI №2 · `Rect2(from: Rect2i)`
- Конструктор ABI №3 · `Rect2(position: Vector2, size: Vector2)`
- Конструктор ABI №4 · `Rect2(x: float, y: float, width: float, height: float)`
