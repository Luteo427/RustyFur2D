# Rect2i

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Rect2i.xml)

Двумерная ограничивающая рамка, выровненная по осям, с использованием целочисленных координат.

Встроенный тип [Variant](type-Variant.md) [Rect2i](type-Rect2i.md) представляет собой выровненный по осям прямоугольник в двумерном пространстве с использованием целочисленных координат. Он определяется его `position` и `size`, которые являются [Vector2i](type-Vector2i.md). Поскольку он не вращается, он часто используется для быстрых тестов на перекрытие (см. `intersects`).
Для координат с плавающей точкой см. [Rect2](type-Rect2.md).
**Примечание:** Отрицательные значения для `size` не поддерживаются. При отрицательном размере большинство методов [Rect2i](type-Rect2i.md) работают некорректно. Используйте `abs`, чтобы получить эквивалентный [Rect2i](type-Rect2i.md) с неотрицательным размером.
**Примечание:** В булевом контексте [Rect2i](type-Rect2i.md) оценивается как `false`, если и `position`, и `size` равны нулю (равно `Vector2i.ZERO`). В противном случае всегда принимается значение `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Vector math](../manual/tutorials/math/vector_math.html)

## Методы

<a id="entry-fc8583d5886fb1"></a>

### `abs() → Rect2i`

[rect2i.h, строка 215](../source/core/a2529f16810f30.html#f22)

Модификаторы `const`

Возвращает [Rect2i](type-Rect2i.md), эквивалентный данному прямоугольнику, с измененной шириной и высотой, которые стали неотрицательными значениями, и с `position`, являющейся верхним левым углом прямоугольника.



```gdscript
var rect = Rect2i(25, 25, -100, -50)
var absolute = rect.abs() # абсолютный — Rect2i(-75, -25, 100, 50)
```




```csharp
var rect = new Rect2I(25, 25, -100, -50);
var absolute = rect.Abs(); // абсолютный — Rect2i(-75, -25, 100, 50)
```



**Примечание:** Рекомендуется использовать этот метод, когда `size` отрицательный, так как большинство других методов в Godot предполагают, что `position` — это верхний левый угол, а `end` — нижний правый угол.

<a id="entry-7e4abfbd65938e"></a>

### `encloses(b: Rect2i) → bool`

[rect2i.h, строка 75](../source/core/a2529f16810f30.html#f7)

Модификаторы `const`

Возвращает `true`, если этот [Rect2i](type-Rect2i.md) полностью охватывает другой.

<a id="entry-ccbee0d062bcc7"></a>

### `expand(to: Vector2i) → Rect2i`

[rect2i.h, строка 182](../source/core/a2529f16810f30.html#f20)

Модификаторы `const`

Возвращает копию этого прямоугольника, расширенную для выравнивания краев с заданной точкой `to`, если это необходимо.



```gdscript
var rect = Rect2i(0, 0, 5, 2)

rect = rect.expand(Vector2i(10, 0)) # прямоугольник равен Rect2i(0, 0, 10, 2)
rect = rect.expand(Vector2i(-5, 5)) # прямоугольник равен Rect2i(-5, 0, 15, 5)
```




```csharp
var rect = new Rect2I(0, 0, 5, 2);

rect = rect.Expand(new Vector2I(10, 0)); // прямоугольник равен Rect2i(0, 0, 10, 2)
rect = rect.Expand(new Vector2I(-5, 5)); // прямоугольник равен Rect2i(-5, 0, 15, 5)
```

<a id="entry-94a48ad03834c7"></a>

### `get_area() → int`

[rect2i.h, строка 49](../source/core/a2529f16810f30.html#f4)

Модификаторы `const`

Возвращает площадь прямоугольника. Это эквивалентно `size.x * size.y`. См. также `has_area`.

<a id="entry-f9a374a2307f81"></a>

### `get_center() → Vector2i`

[rect2i.h, строка 51](../source/core/a2529f16810f30.html#f5)

Модификаторы `const`

Возвращает центральную точку прямоугольника. Это то же самое, что `position + (size / 2)`.
**Примечание:** Если `size` нечетный, результат будет округлен в сторону member position].

<a id="entry-a198e135a3cf3f"></a>

### `grow(amount: int) → Rect2i`

[rect2i.h, строка 150](../source/core/a2529f16810f30.html#f16)

Модификаторы `const`

Возвращает копию этого прямоугольника, расширенного со всех сторон на заданный `amount`. Отрицательное `amount` вместо этого сжимает прямоугольник. См. также `grow_individual` и `grow_side`.



```gdscript
var a = Rect2i(4, 4, 8, 8).grow(4) # а — это Rect2i(0, 0, 16, 16)
var b = Rect2i(0, 0, 8, 4).grow(2) # b — это Rect2i(-2, -2, 12, 8)
```




```csharp
var a = new Rect2I(4, 4, 8, 8).Grow(4); // а — это Rect2i(0, 0, 16, 16)
var b = new Rect2I(0, 0, 8, 4).Grow(2); // b — это Rect2i(-2, -2, 12, 8)
```

<a id="entry-a1dd04a0e1cba7"></a>

### `grow_individual(left: int, top: int, right: int, bottom: int) → Rect2i`

[rect2i.h, строка 172](../source/core/a2529f16810f30.html#f19)

Модификаторы `const`

Возвращает копию этого прямоугольника со сторонами `left`, `top`, `right` и `bottom`, расширенными на заданные значения. Отрицательные значения вместо этого сжимают стороны. См. также `grow` и `grow_side`.

<a id="entry-5f38c6a8554b91"></a>

### `grow_side(side: int, amount: int) → Rect2i`

[rect2i.h, строка 159](../source/core/a2529f16810f30.html#f17)

Модификаторы `const`

Возвращает копию этого прямоугольника с его `side`, расширенным на заданное `amount` (см. константы `Side`). Отрицательное `amount` вместо этого сжимает прямоугольник. См. также `grow` и `grow_individual`.

<a id="entry-629e1144294ed3"></a>

### `has_area() → bool`

[rect2i.h, строка 86](../source/core/a2529f16810f30.html#f8)

Модификаторы `const`

Возвращает `true`, если этот прямоугольник имеет положительную ширину и высоту. См. также `get_area`.

<a id="entry-d60809e7a4c64d"></a>

### `has_point(point: Vector2i) → bool`

[rect2i.h, строка 124](../source/core/a2529f16810f30.html#f11)

Модификаторы `const`

Возвращает `true`, если прямоугольник содержит заданный `point`. По соглашению, точки на правом и нижнем краях **не** включены.
**Примечание:** Этот метод ненадежен для [Rect2i](type-Rect2i.md) с *отрицательным* `size`. Сначала используйте `abs`, чтобы получить допустимый прямоугольник.

<a id="entry-c121fdb9331bf1"></a>

### `intersection(b: Rect2i) → Rect2i`

[rect2i.h, строка 91](../source/core/a2529f16810f30.html#f9)

Модификаторы `const`

Возвращает пересечение между этим прямоугольником и `b`. Если прямоугольники не пересекаются, возвращает пустой [Rect2i](type-Rect2i.md).



```gdscript
var a = Rect2i(0, 0, 5, 10)
var b = Rect2i(2, 0, 8, 4)

var c = a.intersection(b) # c — это Rect2i(2, 0, 3, 4)
```




```csharp
var a = new Rect2I(0, 0, 5, 10);
var b = new Rect2I(2, 0, 8, 4);

var c = rect1.Intersection(rect2); // c — это Rect2i(2, 0, 3, 4)
```



**Примечание:** Если вам нужно только узнать, перекрываются ли два прямоугольника, используйте вместо этого `intersects`.

<a id="entry-b014bb49b6abd4"></a>

### `intersects(b: Rect2i) → bool`

[rect2i.h, строка 53](../source/core/a2529f16810f30.html#f6)

Модификаторы `const`

Возвращает `true`, если этот прямоугольник перекрывается с прямоугольником `b`. Края обоих прямоугольников исключаются.

<a id="entry-d2b600ed7630fc"></a>

### `merge(b: Rect2i) → Rect2i`

[rect2i.h, строка 108](../source/core/a2529f16810f30.html#f10)

Модификаторы `const`

Возвращает [Rect2i](type-Rect2i.md), который охватывает этот прямоугольник и `b` по краям. См. также `encloses`.

## Конструкторы

<a id="entry-6f7c1c162a9ce7"></a>

### `Rect2i() → Rect2i`

[rect2i.h, строка 239](../source/core/a2529f16810f30.html#f27) · [rect2i.h, строка 243](../source/core/a2529f16810f30.html#f28)

Создает [Rect2i](type-Rect2i.md) с его `position` и `size`, установленными на `Vector2i.ZERO`.

<a id="entry-5cb815ad05fec1"></a>

### `Rect2i(from: Rect2i) → Rect2i`

[rect2i.h, строка 239](../source/core/a2529f16810f30.html#f27) · [rect2i.h, строка 243](../source/core/a2529f16810f30.html#f28)

Создает [Rect2i](type-Rect2i.md) как копию заданного [Rect2i](type-Rect2i.md).

<a id="entry-736854f3d30635"></a>

### `Rect2i(from: Rect2) → Rect2i`

[rect2i.h, строка 239](../source/core/a2529f16810f30.html#f27) · [rect2i.h, строка 243](../source/core/a2529f16810f30.html#f28)

Создает [Rect2i](type-Rect2i.md) из [Rect2](type-Rect2.md). Координаты с плавающей точкой усекаются.

<a id="entry-ac187eedb765e7"></a>

### `Rect2i(position: Vector2i, size: Vector2i) → Rect2i`

[rect2i.h, строка 239](../source/core/a2529f16810f30.html#f27) · [rect2i.h, строка 243](../source/core/a2529f16810f30.html#f28)

Создает [Rect2i](type-Rect2i.md) по `position` и `size`.

<a id="entry-16ccb3cab51c24"></a>

### `Rect2i(x: int, y: int, width: int, height: int) → Rect2i`

[rect2i.h, строка 239](../source/core/a2529f16810f30.html#f27) · [rect2i.h, строка 243](../source/core/a2529f16810f30.html#f28)

Создает [Rect2i](type-Rect2i.md), устанавливая его `position` на (`x`, `y`), а его `size` на (`width`, `height`).

## Операторы

<a id="entry-0f175f471a59d5"></a>

### `operator !=(right: Rect2i) → bool`

Возвращает `true`, если `position` или `size` обоих прямоугольников не равны.

<a id="entry-9ee7636a6e3bca"></a>

### `operator ==(right: Rect2i) → bool`

Возвращает `true`, если `position` и `size` прямоугольников равны.

## Свойства

<a id="entry-824e7b7789063a"></a>

### `end`

Тип `Vector2i` · По умолчанию `Vector2i(0, 0)`

Конечная точка. Обычно это нижний правый угол прямоугольника, и эквивалентно `position + size`. Установка этой точки влияет на `size`.

<a id="entry-f9f73e2e142a3f"></a>

### `position`

Тип `Vector2i` · По умолчанию `Vector2i(0, 0)`

Начальная точка. Обычно это верхний левый угол прямоугольника.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector2i` · По умолчанию `Vector2i(0, 0)`

Ширина и высота прямоугольника, начиная с `position`. Установка этого значения также влияет на точку `end`.
**Примечание:** Рекомендуется устанавливать ширину и высоту на неотрицательные значения, так как большинство методов в Godot предполагают, что `position` — это верхний левый угол, а `end` — это нижний правый угол. Чтобы получить эквивалентный прямоугольник с неотрицательным размером, используйте `abs`.

## Реализация в исходниках

- [core/math/rect2i.cpp](../source/core/70e6a9fe8d945c.html)
- [core/math/rect2i.h](../source/core/a2529f16810f30.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Rect2i == Variant → bool`
- `Rect2i != Variant → bool`
- `Rect2i not  → bool`
- `Rect2i == Rect2i → bool`
- `Rect2i != Rect2i → bool`
- `Rect2i in Dictionary → bool`
- `Rect2i in Array → bool`
- Конструктор ABI №0 · `Rect2i()`
- Конструктор ABI №1 · `Rect2i(from: Rect2i)`
- Конструктор ABI №2 · `Rect2i(from: Rect2)`
- Конструктор ABI №3 · `Rect2i(position: Vector2i, size: Vector2i)`
- Конструктор ABI №4 · `Rect2i(x: int, y: int, width: int, height: int)`
