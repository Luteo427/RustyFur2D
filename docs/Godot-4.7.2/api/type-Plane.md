# Plane

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Plane.xml)

Плоскость в нормальной форме Гессе (Hessian).

Представляет собой нормализованное уравнение плоскости. `normal` — нормаль плоскости (a, b, c нормализованы), а `d` — расстояние от начала координат до плоскости (в направлении «нормали»). «Над» или «Выше» плоскости считается сторона плоскости, в сторону которой направлена нормаль.
**Примечание:** В логическом контексте плоскость будет оцениваться как `false`, если все её компоненты равны `0`. В противном случае плоскость всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)

## Методы

<a id="entry-bd306d85f7de82"></a>

### `distance_to(point: Vector3) → float`

[plane.h, строка 110](../source/core/c0f70da37e7ad2.html#f9)

Модификаторы `const`

Возвращает кратчайшее расстояние от плоскости до позиции `point`. Если точка находится выше плоскости, расстояние будет положительным. Если ниже, расстояние будет отрицательным.

<a id="entry-ef05129354112d"></a>

### `get_center() → Vector3`

[plane.h, строка 58](../source/core/c0f70da37e7ad2.html#f2)

Модификаторы `const`

Возвращает центр плоскости.

<a id="entry-5413aae7b55f57"></a>

### `has_point(point: Vector3, tolerance: float = 1e-05) → bool`

[plane.h, строка 114](../source/core/c0f70da37e7ad2.html#f10)

Модификаторы `const`

Возвращает `true`, если `point` находится внутри плоскости. Сравнение использует пользовательский минимальный порог `tolerance`.

<a id="entry-5e1dfe986cd79b"></a>

### `intersect_3(b: Plane, c: Plane) → Variant`

[plane.cpp, строка 81](../source/core/fd646ece10f283.html#f4)

Модификаторы `const`

Возвращает точку пересечения трех плоскостей `b`, `c` и этой плоскости. Если пересечение не найдено, возвращается `null`.

<a id="entry-1e94b2c857ccf5"></a>

### `intersects_ray(from: Vector3, dir: Vector3) → Variant`

[plane.cpp, строка 103](../source/core/fd646ece10f283.html#f5)

Модификаторы `const`

Возвращает точку пересечения луча, состоящего из позиции `from` и направления нормали `dir` с этой плоскостью. Если пересечение не найдено, возвращается `null`.

<a id="entry-18aee9e4ee8664"></a>

### `intersects_segment(from: Vector3, to: Vector3) → Variant`

[plane.cpp, строка 124](../source/core/fd646ece10f283.html#f6)

Модификаторы `const`

Возвращает точку пересечения сегмента от позиции `from` до позиции `to` с этой плоскостью. Если пересечение не найдено, возвращается `null`.

<a id="entry-12077e6b385c62"></a>

### `is_equal_approx(to_plane: Plane) → bool`

[plane.cpp, строка 177](../source/core/fd646ece10f283.html#f11)

Модификаторы `const`

Возвращает `true`, если эта плоскость и `to_plane` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[plane.cpp, строка 185](../source/core/fd646ece10f283.html#f13)

Модификаторы `const`

Возвращает `true`, если эта плоскость конечна, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-6c6f5914a288f2"></a>

### `is_point_over(point: Vector3) → bool`

[plane.h, строка 106](../source/core/c0f70da37e7ad2.html#f8)

Модификаторы `const`

Возвращает `true`, если `point` расположена над плоскостью.

<a id="entry-4d9f98e42843c4"></a>

### `normalized() → Plane`

[plane.cpp, строка 56](../source/core/fd646ece10f283.html#f2)

Модификаторы `const`

Возвращает копию плоскости с нормализованным `normal` (то есть это единичный вектор). Возвращает `Plane(0, 0, 0, 0)`, если `normal` не может быть нормализован (он имеет нулевую длину).

<a id="entry-15e3ce3dea5337"></a>

### `project(point: Vector3) → Vector3`

[plane.h, строка 76](../source/core/c0f70da37e7ad2.html#f3)

Модификаторы `const`

Возвращает ортогональную проекцию `point` на точку на плоскости.

## Конструкторы

<a id="entry-179f76aaa22611"></a>

### `Plane() → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает инициализированную по умолчанию [Plane](type-Plane.md) со всеми компонентами, установленными на `0`.

<a id="entry-8e1a9d79c8a89d"></a>

### `Plane(from: Plane) → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает [Plane](type-Plane.md) как копию заданной [Plane](type-Plane.md).

<a id="entry-57f964f2c50d22"></a>

### `Plane(a: float, b: float, c: float, d: float) → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает плоскость из четырех параметров. Три компонента `normal` результирующей плоскости — `a`, `b` и `c`, а плоскость имеет расстояние `d` от начала координат.

<a id="entry-d115660c539956"></a>

### `Plane(normal: Vector3) → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает плоскость из вектора нормали. Плоскость пересечет начало координат.
`normal` плоскости должен быть единичным вектором.

<a id="entry-8045c31f3addd0"></a>

### `Plane(normal: Vector3, d: float) → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает плоскость из вектора нормали и расстояния плоскости от начала координат.
`normal` плоскости должен быть единичным вектором.

<a id="entry-11d80672ff7410"></a>

### `Plane(normal: Vector3, point: Vector3) → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает плоскость из вектора нормали и точки на плоскости.
`normal` плоскости должен быть единичным вектором.

<a id="entry-1cc5684038a724"></a>

### `Plane(point1: Vector3, point2: Vector3, point3: Vector3) → Plane`

[plane.h, строка 93](../source/core/c0f70da37e7ad2.html#f7) · [plane.h, строка 120](../source/core/c0f70da37e7ad2.html#f11) · [plane.h, строка 125](../source/core/c0f70da37e7ad2.html#f12) · [plane.h, строка 130](../source/core/c0f70da37e7ad2.html#f13) · [Plane.cs, строка 288](../source/modules/ed376563b4986f.html#f10) · [Plane.cs, строка 299](../source/modules/ed376563b4986f.html#f11) · [Plane.cs, строка 311](../source/modules/ed376563b4986f.html#f12) · [Plane.cs, строка 323](../source/modules/ed376563b4986f.html#f13) · [Plane.cs, строка 335](../source/modules/ed376563b4986f.html#f14)

Создает плоскость из трех точек, указанных по часовой стрелке.

## Операторы

<a id="entry-62d5251db48172"></a>

### `operator !=(right: Plane) → bool`

Возвращает `true`, если плоскости не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-0949a0bfa747d2"></a>

### `operator *(right: Transform3D) → Plane`

Обратно преобразует (умножает) [Plane](type-Plane.md) на заданную матрицу преобразования [Transform3D](type-Transform3D.md).
`plane * transform` эквивалентно `transform.affine_inverse() * plane`. См. `Transform3D.affine_inverse`.

<a id="entry-f78e7117cca24f"></a>

### `operator ==(right: Plane) → bool`

Возвращает `true`, если плоскости точно равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

<a id="entry-dc83e2c58a2297"></a>

### `operator unary+() → Plane`

Возвращает то же значение, как если бы `+` не было. Унарный `+` ничего не делает, но иногда он может сделать ваш код более читаемым.

<a id="entry-8d383e67dfb4df"></a>

### `operator unary-() → Plane`

Возвращает отрицательное значение [Plane](type-Plane.md). Это то же самое, что и запись `Plane(-p.normal, -p.d)`. Эта операция меняет направление вектора нормали, а также меняет значение расстояния, в результате чего Plane находится в том же месте, но смотрит в противоположном направлении.

## Свойства

<a id="entry-fa27331b6b5751"></a>

### `d`

Тип `float` · По умолчанию `0.0`

Расстояние от начала координат до плоскости, выраженное через `normal` (в соответствии с его направлением и величиной). Фактическое абсолютное расстояние от начала координат до плоскости можно вычислить как `abs(d) / normal.length()` (если `normal` имеет нулевую длину, то эта [Plane](type-Plane.md) не представляет допустимую плоскость).
В скалярном уравнении плоскости `ax + by + cz = d` это `d`, тогда как координаты `(a, b, c)` представлены свойством `normal`.

<a id="entry-8c4149da875685"></a>

### `normal`

Тип `Vector3` · По умолчанию `Vector3(0, 0, 0)`

Нормаль плоскости, обычно единичный вектор. Не должен быть нулевым вектором, так как [Plane](type-Plane.md) с такой `normal` не представляет допустимую плоскость.
В скалярном уравнении плоскости `ax + by + cz = d` это вектор `(a, b, c)`, где `d` — свойство `d`.

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `float` · По умолчанию `0.0`

Компонент X вектора `normal` плоскости.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `float` · По умолчанию `0.0`

Компонент Y вектора `normal` плоскости.

<a id="entry-6b59cbd3bf72d9"></a>

### `z`

Тип `float` · По умолчанию `0.0`

Компонент Z вектора `normal` плоскости.

## Константы и перечисления

<a id="entry-c22925337fd9d1"></a>

### `PLANE_YZ`

Значение `Plane(1, 0, 0, 0)`

Плоскость, простирающаяся по осям Y и Z (нормальный вектор точек +X).

<a id="entry-2e64a10ef92701"></a>

### `PLANE_XZ`

Значение `Plane(0, 1, 0, 0)`

Плоскость, простирающаяся по осям X и Z (нормальный вектор точек +Y).

<a id="entry-aeffd42a6f9ddf"></a>

### `PLANE_XY`

Значение `Plane(0, 0, 1, 0)`

Плоскость, простирающаяся по осям X и Y (нормальный вектор точек +Z).

## Реализация в исходниках

- [core/math/plane.cpp](../source/core/fd646ece10f283.html)
- [core/math/plane.h](../source/core/c0f70da37e7ad2.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Plane == Variant → bool`
- `Plane != Variant → bool`
- `Plane unary-  → Plane`
- `Plane unary+  → Plane`
- `Plane not  → bool`
- `Plane == Plane → bool`
- `Plane != Plane → bool`
- `Plane * Transform3D → Plane`
- `Plane in Dictionary → bool`
- `Plane in Array → bool`
- Конструктор ABI №0 · `Plane()`
- Конструктор ABI №1 · `Plane(from: Plane)`
- Конструктор ABI №2 · `Plane(normal: Vector3)`
- Конструктор ABI №3 · `Plane(normal: Vector3, d: float)`
- Конструктор ABI №4 · `Plane(normal: Vector3, point: Vector3)`
- Конструктор ABI №5 · `Plane(point1: Vector3, point2: Vector3, point3: Vector3)`
- Конструктор ABI №6 · `Plane(a: float, b: float, c: float, d: float)`
