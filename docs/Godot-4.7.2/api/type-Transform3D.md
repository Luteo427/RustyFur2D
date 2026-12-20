# Transform3D

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Transform3D.xml)

Матрица 3×4, представляющая трехмерное преобразование.

Встроенный тип [Variant](type-Variant.md) [Transform3D](type-Transform3D.md) — это матрица 3×4, представляющая преобразование в трехмерном пространстве. Он содержит [Basis](type-Basis.md), который сам по себе может представлять вращение, масштаб и сдвиг. Кроме того, в сочетании с собственным `origin` преобразование также может представлять перемещение.
Для общего введения см. [Матрицы и преобразования](../manual/tutorials/math/matrices_and_transforms.html).
**Примечание:** Godot использует [правую систему координат](https://en.wikipedia.org/wiki/Right-hand_rule), что является общепринятым стандартом. Для направлений соглашение для встроенных типов, таких как [Camera3D](type-Camera3D.md), заключается в том, что -Z указывает вперёд (+X — вправо, +Y — вверх, а +Z — назад). Другие объекты могут использовать другие соглашения о направлениях. Для получения дополнительной информации см. руководство [Условия направления 3D-активов](../manual/tutorials/assets_pipeline/importing_3d_scenes/model_export_considerations.html#d-asset-direction-conventions).
**Примечание:** В логическом контексте Transform3D будет оцениваться как `false`, если он равен `IDENTITY`. В противном случае Transform3D всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Matrices and transforms](../manual/tutorials/math/matrices_and_transforms.html)
- [Using 3D transforms](../manual/tutorials/3d/using_transforms.html)
- [Matrix Transform Demo](https://godotengine.org/asset-library/asset/2787)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [2.5D Game Demo](https://godotengine.org/asset-library/asset/2783)

## Методы

<a id="entry-83e33278aef729"></a>

### `affine_inverse() → Transform3D`

[transform_3d.cpp, строка 40](../source/core/eb13cb2f98ecee.html#f1)

Модификаторы `const`

Возвращает инвертированную версию этого преобразования. В отличие от `inverse`, этот метод работает практически с любым `basis`, включая неравномерные, но медленнее. См. также `Basis.inverse`.
**Примечание:** Чтобы этот метод возвращал правильно, `basis` преобразования должен иметь определитель, который не равен точно `0.0` (см. `Basis.determinant`).

<a id="entry-2a7ccd72185099"></a>

### `interpolate_with(xform: Transform3D, weight: float) → Transform3D`

[transform_3d.cpp, строка 96](../source/core/eb13cb2f98ecee.html#f10)

Модификаторы `const`

Возвращает результат линейной интерполяции между этим преобразованием и `xform` по заданному `weight`. 
`weight` должен быть между `0.0` и `1.0` (включительно). Значения вне этого диапазона разрешены и могут использоваться для выполнения *экстраполяции*.

<a id="entry-cd3cf0de70dbe5"></a>

### `inverse() → Transform3D`

[transform_3d.cpp, строка 51](../source/core/eb13cb2f98ecee.html#f3)

Модификаторы `const`

Возвращает [инвертированную версию этого преобразования](https://en.wikipedia.org/wiki/Invertible_matrix). См. также `Basis.inverse`.
**Примечание:** Чтобы этот метод возвращал правильно, `basis` преобразования должен быть *ортонормальным* (см. `orthonormalized`). Это означает, что базис должен представлять только поворот. Если это не так, используйте вместо этого `affine_inverse`.

<a id="entry-58c94c1b2b2854"></a>

### `is_equal_approx(xform: Transform3D) → bool`

[transform_3d.cpp, строка 173](../source/core/eb13cb2f98ecee.html#f23)

Модификаторы `const`

Возвращает `true`, если это преобразование и `xform` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[transform_3d.cpp, строка 181](../source/core/eb13cb2f98ecee.html#f25)

Модификаторы `const`

Возвращает `true`, если это преобразование конечно, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-309747632c1437"></a>

### `looking_at(target: Vector3, up: Vector3 = Vector3(0, 1, 0), use_model_front: bool = false) → Transform3D`

[transform_3d.cpp, строка 79](../source/core/eb13cb2f98ecee.html#f8)

Модификаторы `const`

Возвращает копию этого преобразования, повернутую так, чтобы прямая ось (-Z) указывала на позицию `target`.
Верхняя ось (+Y) указывает как можно ближе к вектору `up`, оставаясь перпендикулярной прямой оси. Результирующее преобразование ортонормализовано. Существующая информация о вращении, масштабе и наклоне из исходного преобразования отбрасывается. Векторы `target` и `up` не могут быть нулевыми, не могут быть параллельны друг другу и определены в глобальном/родительском пространстве.
Если `use_model_front` равно `true`, ось +Z (фронт актива) рассматривается как прямая (подразумевается, что +X слева) и указывает на позицию `target`. По умолчанию ось -Z (камера впереди) рассматривается как прямая (подразумевается, что +X справа).

<a id="entry-8a2f4ebdafd6e6"></a>

### `orthonormalized() → Transform3D`

[transform_3d.cpp, строка 157](../source/core/eb13cb2f98ecee.html#f20)

Модификаторы `const`

Возвращает копию этого преобразования с его `basis` ортонормированным. Ортонормированный базис является как *перпендикулярный* (оси перпендикулярны друг другу), так и *нормализованным* (оси имеют длину `1.0`), что также означает, что он может представлять только поворот. См. также `Basis.orthonormalized`.

<a id="entry-f7382ddf028546"></a>

### `rotated(axis: Vector3, angle: float) → Transform3D`

[transform_3d.cpp, строка 63](../source/core/eb13cb2f98ecee.html#f5)

Модификаторы `const`

Возвращает копию этого преобразования, повернутую вокруг заданной `axis` на заданный `angle` (в радианах).
`axis` должен быть нормализованным вектором (см. `Vector3.normalized`). Если `angle` положительный, базис поворачивается против часовой стрелки вокруг оси.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование вращения `R` слева, т. е. `R * X`.
Это можно рассматривать как преобразование относительно глобального/родительского кадра.

<a id="entry-66e413c712106a"></a>

### `rotated_local(axis: Vector3, angle: float) → Transform3D`

[transform_3d.cpp, строка 69](../source/core/eb13cb2f98ecee.html#f6)

Модификаторы `const`

Возвращает копию этого преобразования, повернутую вокруг заданной `axis` на заданный `angle` (в радианах).
`axis` должен быть нормализованным вектором в локальной системе координат преобразования. Например, для поворота вокруг локальной оси X используйте `Vector3.RIGHT`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование поворота `R` справа, т. е. `X * R`.
Это можно рассматривать как преобразование относительно локальной системы отсчета.

<a id="entry-b294bb78aa19f6"></a>

### `scaled(scale: Vector3) → Transform3D`

[transform_3d.cpp, строка 118](../source/core/eb13cb2f98ecee.html#f12)

Модификаторы `const`

Возвращает копию этого преобразования, масштабированную заданным коэффициентом `scale`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее масштабирующее преобразование `S` слева, т. е. `S * X`.
Это можно рассматривать как преобразование относительно глобального/родительского кадра.

<a id="entry-360cebc2c032ef"></a>

### `scaled_local(scale: Vector3) → Transform3D`

[transform_3d.cpp, строка 123](../source/core/eb13cb2f98ecee.html#f13)

Модификаторы `const`

Возвращает копию этого преобразования, масштабированную заданным коэффициентом `scale`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее масштабирующее преобразование `S` справа, т. е. `X * S`.
Это можно рассматривать как преобразование относительно локального кадра.

<a id="entry-53f9c78410e208"></a>

### `translated(offset: Vector3) → Transform3D`

[transform_3d.cpp, строка 142](../source/core/eb13cb2f98ecee.html#f17)

Модификаторы `const`

Возвращает копию этого преобразования, переведенную на заданное `offset`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование перевода `T` слева, т. е. `T * X`.
Это можно рассматривать как преобразование относительно глобального/родительского фрейма.

<a id="entry-75c89f650eb225"></a>

### `translated_local(offset: Vector3) → Transform3D`

[transform_3d.cpp, строка 147](../source/core/eb13cb2f98ecee.html#f18)

Модификаторы `const`

Возвращает копию этого преобразования, переведенную на заданное `offset`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование перевода `T` справа, т. е. `X * T`.
Это можно рассматривать как преобразование относительно локального фрейма.

## Конструкторы

<a id="entry-a6bc376ca72b49"></a>

### `Transform3D() → Transform3D`

[transform_3d.h, строка 132](../source/core/4e9959f955a557.html#f7) · [transform_3d.h, строка 135](../source/core/4e9959f955a557.html#f8) · [transform_3d.h, строка 138](../source/core/4e9959f955a557.html#f9) · [Transform3D.cs, строка 338](../source/modules/87add0d0875934.html#f14) · [Transform3D.cs, строка 360](../source/modules/87add0d0875934.html#f15) · [Transform3D.cs, строка 372](../source/modules/87add0d0875934.html#f16) · [Transform3D.cs, строка 385](../source/modules/87add0d0875934.html#f17)

Создает [Transform3D](type-Transform3D.md), идентичный `IDENTITY`.
**Примечание:** В C# это создает [Transform3D](type-Transform3D.md) с его `origin` и компонентами его `basis`, установленными на `Vector3.ZERO`.

<a id="entry-ffb241d8ff952e"></a>

### `Transform3D(from: Transform3D) → Transform3D`

[transform_3d.h, строка 132](../source/core/4e9959f955a557.html#f7) · [transform_3d.h, строка 135](../source/core/4e9959f955a557.html#f8) · [transform_3d.h, строка 138](../source/core/4e9959f955a557.html#f9) · [Transform3D.cs, строка 338](../source/modules/87add0d0875934.html#f14) · [Transform3D.cs, строка 360](../source/modules/87add0d0875934.html#f15) · [Transform3D.cs, строка 372](../source/modules/87add0d0875934.html#f16) · [Transform3D.cs, строка 385](../source/modules/87add0d0875934.html#f17)

Создает [Transform3D](type-Transform3D.md) как копию заданного [Transform3D](type-Transform3D.md).

<a id="entry-52ad952d8ec601"></a>

### `Transform3D(basis: Basis, origin: Vector3) → Transform3D`

[transform_3d.h, строка 132](../source/core/4e9959f955a557.html#f7) · [transform_3d.h, строка 135](../source/core/4e9959f955a557.html#f8) · [transform_3d.h, строка 138](../source/core/4e9959f955a557.html#f9) · [Transform3D.cs, строка 338](../source/modules/87add0d0875934.html#f14) · [Transform3D.cs, строка 360](../source/modules/87add0d0875934.html#f15) · [Transform3D.cs, строка 372](../source/modules/87add0d0875934.html#f16) · [Transform3D.cs, строка 385](../source/modules/87add0d0875934.html#f17)

Создает [Transform3D](type-Transform3D.md) из [Basis](type-Basis.md) и [Vector3](type-Vector3.md).

<a id="entry-3fa92e82acddab"></a>

### `Transform3D(from: Projection) → Transform3D`

[transform_3d.h, строка 132](../source/core/4e9959f955a557.html#f7) · [transform_3d.h, строка 135](../source/core/4e9959f955a557.html#f8) · [transform_3d.h, строка 138](../source/core/4e9959f955a557.html#f9) · [Transform3D.cs, строка 338](../source/modules/87add0d0875934.html#f14) · [Transform3D.cs, строка 360](../source/modules/87add0d0875934.html#f15) · [Transform3D.cs, строка 372](../source/modules/87add0d0875934.html#f16) · [Transform3D.cs, строка 385](../source/modules/87add0d0875934.html#f17)

Создает [Transform3D](type-Transform3D.md) из [Projection](type-Projection.md). Поскольку [Transform3D](type-Transform3D.md) — это матрица 3×4, а [Projection](type-Projection.md) — это матрица 4×4, эта операция обрезает последнюю строку матрицы проекции (`from.x.w`, `from.y.w`, `from.z.w` и `from.w.w` не включены в новое преобразование).

<a id="entry-3b534b2f10e676"></a>

### `Transform3D(x_axis: Vector3, y_axis: Vector3, z_axis: Vector3, origin: Vector3) → Transform3D`

[transform_3d.h, строка 132](../source/core/4e9959f955a557.html#f7) · [transform_3d.h, строка 135](../source/core/4e9959f955a557.html#f8) · [transform_3d.h, строка 138](../source/core/4e9959f955a557.html#f9) · [Transform3D.cs, строка 338](../source/modules/87add0d0875934.html#f14) · [Transform3D.cs, строка 360](../source/modules/87add0d0875934.html#f15) · [Transform3D.cs, строка 372](../source/modules/87add0d0875934.html#f16) · [Transform3D.cs, строка 385](../source/modules/87add0d0875934.html#f17)

Создает [Transform3D](type-Transform3D.md) из четырех значений [Vector3](type-Vector3.md) (также называемых столбцами матрицы).
Первые три аргумента — это оси `basis` (`Basis.x`, `Basis.y` и `Basis.z`).

## Операторы

<a id="entry-ac97256463a3d9"></a>

### `operator !=(right: Transform3D) → bool`

Возвращает `true`, если компоненты обоих преобразований не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-ad975614f7fc32"></a>

### `operator *(right: AABB) → AABB`

Преобразует (умножает) [AABB](type-AABB.md) на эту матрицу преобразования.

<a id="entry-03073e82f740f2"></a>

### `operator *(right: PackedVector3Array) → PackedVector3Array`

Преобразует (умножает) каждый элемент [Vector3](type-Vector3.md) заданного [PackedVector3Array](type-PackedVector3Array.md) на эту матрицу преобразования.
На больших массивах эта операция выполняется намного быстрее, чем преобразование каждого [Vector3](type-Vector3.md) по отдельности.

<a id="entry-5b704c474ce0e3"></a>

### `operator *(right: Plane) → Plane`

Преобразует (умножает) [Plane](type-Plane.md) на эту матрицу преобразования.

<a id="entry-c8fa6b3c9d9cba"></a>

### `operator *(right: Transform3D) → Transform3D`

Преобразует (умножает) это преобразование на преобразование `right`.
Это операция, выполняемая между родительским и дочерним [Node3D](type-Node3D.md)-ми.
**Примечание:** Если вам нужно изменить только один атрибут этого преобразования, рассмотрите возможность использования одного из следующих методов:
- Для перевода см. `moved` или `moved_local`.
- Для поворота см. `rotated` или `rotated_local`.
- Для масштабирования см. `scaled` или `scaled_local`.

<a id="entry-44578dfd0dafb8"></a>

### `operator *(right: Vector3) → Vector3`

Преобразует (умножает) [Vector3](type-Vector3.md) на эту матрицу преобразования.

<a id="entry-f497e9c420b707"></a>

### `operator *(right: float) → Transform3D`

Умножает все компоненты [Transform3D](type-Transform3D.md) на заданный [float](type-float.md), включая `origin`. Это влияет на масштаб преобразования равномерно, масштабируя `basis`.

<a id="entry-99b6932604558f"></a>

### `operator *(right: int) → Transform3D`

Умножает все компоненты [Transform3D](type-Transform3D.md) на заданное [int](type-int.md), включая `origin`. Это влияет на масштаб преобразования равномерно, масштабируя `basis`.

<a id="entry-ee5b0be0bbb2ea"></a>

### `operator /(right: float) → Transform3D`

Делит все компоненты [Transform3D](type-Transform3D.md) на заданный [float](type-float.md), включая `origin`. Это равномерно влияет на масштаб преобразования, масштабируя `basis`.

<a id="entry-7cc4a2ad8b78ba"></a>

### `operator /(right: int) → Transform3D`

Делит все компоненты [Transform3D](type-Transform3D.md) на заданное [int](type-int.md), включая `origin`. Это равномерно влияет на масштаб преобразования, масштабируя `basis`.

<a id="entry-a1ba4535f40f7a"></a>

### `operator ==(right: Transform3D) → bool`

Возвращает `true`, если компоненты обоих преобразований в точности равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

## Свойства

<a id="entry-f0785f730d0e42"></a>

### `basis`

Тип `Basis` · По умолчанию `Basis(1, 0, 0, 0, 1, 0, 0, 0, 1)`

[Basis](type-Basis.md) этого преобразования. Он состоит из 3 осей (`Basis.x`, `Basis.y` и `Basis.z`). Вместе они представляют вращение, масштаб и сдвиг преобразования.

<a id="entry-e9d6188e0c860c"></a>

### `origin`

Тип `Vector3` · По умолчанию `Vector3(0, 0, 0)`

Смещение трансляции этого преобразования. В трехмерном пространстве это можно рассматривать как позицию.

## Константы и перечисления

<a id="entry-867ad049211954"></a>

### `IDENTITY`

Значение `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

Тождество [Transform3D](type-Transform3D.md). Это преобразование без перемещения, без вращения и масштабом `Vector3.ONE`. Его `basis` равен `Basis.IDENTITY`. Это также означает, что:
- Его `Basis.x` указывает вправо (`Vector3.RIGHT`);
- Его `Basis.y` указывает вверх (`Vector3.UP`);
- Его `Basis.z` указывает назад (`Vector3.BACK`).


```
var transform = Transform3D.IDENTITY
var basis = transform.basis
print("| X | Y | Z | Origin")
print("| %.f | %.f | %.f | %.f" % [basis.x.x, basis.y.x, basis.z.x, transform.origin.x])
print("| %.f | %.f | %.f | %.f" % [basis.x.y, basis.y.y, basis.z.y, transform.origin.y])
print("| %.f | %.f | %.f | %.f" % [basis.x.z, basis.y.z, basis.z.z, transform.origin.z])
# Выводит:
# | X | Y | Z | Origin
# | 1 | 0 | 0 | 0
# | 0 | 1 | 0 | 0
# | 0 | 0 | 1 | 0
```


Если [Vector3](type-Vector3.md), [AABB](type-AABB.md), [Plane](type-Plane.md), [PackedVector3Array](type-PackedVector3Array.md) или другой [Transform3D](type-Transform3D.md) преобразуется (умножается) этой константой, то преобразование не происходит.
**Примечание:** В GDScript эта константа эквивалентна созданию `Transform3D` без каких-либо аргументов. Ее можно использовать для того, чтобы сделать ваш код более понятным и для согласованности с C#.

<a id="entry-b9e2069a49e4f9"></a>

### `FLIP_X`

Значение `Transform3D(-1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0)`

[Transform3D](type-Transform3D.md) с зеркальным отражением, примененным перпендикулярно плоскости YZ. Его `basis` равен `Basis.FLIP_X`.

<a id="entry-7d9c3632326f4a"></a>

### `FLIP_Y`

Значение `Transform3D(1, 0, 0, 0, -1, 0, 0, 0, 1, 0, 0, 0)`

[Transform3D](type-Transform3D.md) с зеркальным отражением, примененным перпендикулярно плоскости XZ. Его `basis` равен `Basis.FLIP_Y`.

<a id="entry-6c52fb1c816a09"></a>

### `FLIP_Z`

Значение `Transform3D(1, 0, 0, 0, 1, 0, 0, 0, -1, 0, 0, 0)`

[Transform3D](type-Transform3D.md) с зеркальным отражением, примененным перпендикулярно плоскости XY. Его `basis` равен `Basis.FLIP_Z`.

## Реализация в исходниках

- [core/math/transform_3d.cpp](../source/core/eb13cb2f98ecee.html)
- [core/math/transform_3d.h](../source/core/4e9959f955a557.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Transform3D == Variant → bool`
- `Transform3D != Variant → bool`
- `Transform3D not  → bool`
- `Transform3D * int → Transform3D`
- `Transform3D / int → Transform3D`
- `Transform3D * float → Transform3D`
- `Transform3D / float → Transform3D`
- `Transform3D * Vector3 → Vector3`
- `Transform3D * Plane → Plane`
- `Transform3D * AABB → AABB`
- `Transform3D == Transform3D → bool`
- `Transform3D != Transform3D → bool`
- `Transform3D * Transform3D → Transform3D`
- `Transform3D in Dictionary → bool`
- `Transform3D in Array → bool`
- `Transform3D * PackedVector3Array → PackedVector3Array`
- Конструктор ABI №0 · `Transform3D()`
- Конструктор ABI №1 · `Transform3D(from: Transform3D)`
- Конструктор ABI №2 · `Transform3D(basis: Basis, origin: Vector3)`
- Конструктор ABI №3 · `Transform3D(x_axis: Vector3, y_axis: Vector3, z_axis: Vector3, origin: Vector3)`
- Конструктор ABI №4 · `Transform3D(from: Projection)`
