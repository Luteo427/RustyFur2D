# Transform2D

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Transform2D.xml)

Матрица 2×3, представляющая двумерное преобразование.

Встроенный тип [Variant](type-Variant.md) [Transform2D](type-Transform2D.md) — это матрица [2×3](https://en.wikipedia.org/wiki/Matrix_(mathematics)), представляющая преобразование в двумерном пространстве. Она содержит три значения [Vector2](type-Vector2.md): `x`, `y` и `origin`. Вместе они могут представлять перемещение, вращение, масштаб и наклон.
Оси `x` и `y` образуют матрицу 2×2, известную как **базис** преобразования. Длина каждой оси (`Vector2.length`) влияет на масштаб преобразования, а направление всех осей влияет на вращение. Обычно обе оси перпендикулярны друг другу. Однако при повороте одной оси по отдельности преобразование становится перекошенным. Применение перекошенного преобразования к двумерному спрайту приведет к искажению спрайта.
Для общего введения см. [Матрицы и преобразования](../manual/tutorials/math/matrices_and_transforms.html) учебник.
**Примечание:** В отличие от [Transform3D](type-Transform3D.md), нет 2D-эквивалента типу [Basis](type-Basis.md). Все упоминания «basis» относятся к компонентам `x` и `y` [Transform2D](type-Transform2D.md).
**Примечание:** В логическом контексте Transform2D будет оцениваться как `false`, если он равен `IDENTITY`. В противном случае Transform2D всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Matrices and transforms](../manual/tutorials/math/matrices_and_transforms.html)
- [Matrix Transform Demo](https://godotengine.org/asset-library/asset/2787)
- [2.5D Game Demo](https://godotengine.org/asset-library/asset/2783)

## Методы

<a id="entry-df5abbc1e9293d"></a>

### `affine_inverse() → Transform2D`

[transform_2d.cpp, строка 62](../source/core/4ef4c0db82f902.html#f3)

Модификаторы `const`

Возвращает инвертированную версию этого преобразования. В отличие от `inverse`, этот метод работает практически с любым базисом, включая неравномерные, но медленнее.
**Примечание:** Чтобы этот метод возвращал правильно, базис преобразования должен иметь определитель, который не равен в точности `0.0` (см. `determinant`).

<a id="entry-ac9848624f7ce6"></a>

### `basis_xform(v: Vector2) → Vector2`

[transform_2d.h, строка 202](../source/core/7ed534847174e3.html#f21)

Модификаторы `const`

Возвращает копию вектора `v`, преобразованного (умноженного) на матрицу базиса преобразования. В отличие от оператора умножения (`*`), этот метод игнорирует `origin`.

<a id="entry-3bf3f519035df4"></a>

### `basis_xform_inv(v: Vector2) → Vector2`

[transform_2d.h, строка 208](../source/core/7ed534847174e3.html#f22)

Модификаторы `const`

Возвращает копию вектора `v`, преобразованного (умноженного) на матрицу базиса обратного преобразования (см. `inverse`). Этот метод игнорирует `origin`.
**Примечание:** Этот метод предполагает, что базис этого преобразования является *ортонормальным* (см. `orthonormalized`). Если базис не является ортонормальным, вместо него следует использовать `transform.affine_inverse().basis_xform(vector)` (см. `affine_inverse`).

<a id="entry-570942ff305b4d"></a>

### `determinant() → float`

[transform_2d.cpp, строка 259](../source/core/4ef4c0db82f902.html#f35)

Модификаторы `const`

Возвращает [определитель](https://en.wikipedia.org/wiki/Determinant) матрицы этого базиса преобразования. Для продвинутой математики это число может использоваться для определения нескольких атрибутов:
- Если определитель равен точно `0.0`, базис необратим (см. `inverse`).
- Если определитель — отрицательное число, базис представляет собой отрицательный масштаб.
**Примечание:** Если масштаб базиса одинаков для каждой оси, его определитель всегда равен этому масштабу в степени 2.

<a id="entry-0d0a81ee317213"></a>

### `get_origin() → Vector2`

[transform_2d.h, строка 94](../source/core/7ed534847174e3.html#f4)

Модификаторы `const`

Возвращает перевод этого преобразования. Эквивалентно `origin`.

<a id="entry-6e2cccd114017b"></a>

### `get_rotation() → float`

[transform_2d.cpp, строка 82](../source/core/4ef4c0db82f902.html#f7)

Модификаторы `const`

Возвращает поворот этого преобразования (в радианах). Это эквивалентно углу `x` (см. `Vector2.angle`).

<a id="entry-cc8a4e45f7864f"></a>

### `get_scale() → Vector2`

[transform_2d.cpp, строка 115](../source/core/4ef4c0db82f902.html#f11)

Модификаторы `const`

Возвращает длину `x` и `y` как [Vector2](type-Vector2.md). Если основа этого преобразования не перекошена, это значение является коэффициентом масштабирования. Оно не зависит от вращения.



```gdscript
var my_transform = Transform2D(
	Vector2(2, 0),
	Vector2(0, 4),
	Vector2(0, 0)
)
# Поворот Transform2D любым способом сохраняет его масштаб.
my_transform = my_transform.rotated(TAU / 2)

print(my_transform.get_scale()) # Prints (2.0, 4.0)
```




```csharp
var myTransform = new Transform2D(
	Vector3(2.0f, 0.0f),
	Vector3(0.0f, 4.0f),
	Vector3(0.0f, 0.0f)
);
// Поворот Transform2D любым способом сохраняет его масштаб.
myTransform = myTransform.Rotated(Mathf.Tau / 2.0f);

GD.Print(myTransform.GetScale()); // Prints (2, 4)
```



**Примечание:** Если значение, возвращаемое `determinant`, отрицательное, масштаб также будет отрицательным.

<a id="entry-326e0a965dcebe"></a>

### `get_skew() → float`

[transform_2d.cpp, строка 72](../source/core/4ef4c0db82f902.html#f5)

Модификаторы `const`

Возвращает наклон данного преобразования (в радианах).

<a id="entry-c4f20053d5e539"></a>

### `interpolate_with(xform: Transform2D, weight: float) → Transform2D`

[transform_2d.cpp, строка 263](../source/core/4ef4c0db82f902.html#f36)

Модификаторы `const`

Возвращает результат линейной интерполяции между этим преобразованием и `xform` по заданному `weight`. 
`weight` должен быть между `0.0` и `1.0` (включительно). Значения вне этого диапазона разрешены и могут использоваться для выполнения *экстраполяции*.

<a id="entry-7ae94e45e4c5c8"></a>

### `inverse() → Transform2D`

[transform_2d.cpp, строка 42](../source/core/4ef4c0db82f902.html#f1)

Модификаторы `const`

Возвращает [инвертированную версию этого преобразования](https://en.wikipedia.org/wiki/Invertible_matrix).
**Примечание:** Чтобы этот метод возвращал правильно, базис преобразования должен быть *ортонормальным* (см. `orthonormalized`). Это означает, что базис должен представлять только поворот. Если это не так, используйте вместо этого `affine_inverse`.

<a id="entry-3194c23ec0ed3b"></a>

### `is_conformal() → bool`

[transform_2d.cpp, строка 168](../source/core/4ef4c0db82f902.html#f19)

Модификаторы `const`

Возвращает `true`, если базис этого преобразования конформный. Конформный базис является как *ортогональным* (оси перпендикулярны друг другу), так и *равномерным* (оси имеют одинаковую длину). Этот метод может быть особенно полезен при физических расчетах.

<a id="entry-c2165d2f7c6cc5"></a>

### `is_equal_approx(xform: Transform2D) → bool`

[transform_2d.cpp, строка 180](../source/core/4ef4c0db82f902.html#f20)

Модификаторы `const`

Возвращает `true`, если это преобразование и `xform` приблизительно равны, путем запуска `@GlobalScope.is_equal_approx` для каждого компонента.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[transform_2d.cpp, строка 188](../source/core/4ef4c0db82f902.html#f22)

Модификаторы `const`

Возвращает `true`, если это преобразование конечно, вызывая `@GlobalScope.is_finite` для каждого компонента.

<a id="entry-60fd1af3b5a118"></a>

### `looking_at(target: Vector2 = Vector2(0, 0)) → Transform2D`

[transform_2d.cpp, строка 192](../source/core/4ef4c0db82f902.html#f23)

Модификаторы `const`

Возвращает копию преобразования, повернутую таким образом, что повернутая ось X указывает на позицию `target` в глобальном пространстве.

<a id="entry-4610a60c3c9058"></a>

### `orthonormalized() → Transform2D`

[transform_2d.cpp, строка 162](../source/core/4ef4c0db82f902.html#f18)

Модификаторы `const`

Возвращает копию этого преобразования с ортонормированным базисом. Ортонормированный базис является как *ортогональным* (оси перпендикулярны друг другу), так и *нормализованным* (оси имеют длину `1.0`), что также означает, что он может представлять только поворот.

<a id="entry-c01f1edf4107c2"></a>

### `rotated(angle: float) → Transform2D`

[transform_2d.cpp, строка 249](../source/core/4ef4c0db82f902.html#f33)

Модификаторы `const`

Возвращает копию этого преобразования, повернутую на заданный `angle` (в радианах).
Если `angle` положительно, преобразование поворачивается по часовой стрелке.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование поворота `R` слева, т. е. `R * X`.
Это можно рассматривать как преобразование относительно глобального/родительского кадра.

<a id="entry-e0788439e5c24e"></a>

### `rotated_local(angle: float) → Transform2D`

[transform_2d.cpp, строка 254](../source/core/4ef4c0db82f902.html#f34)

Модификаторы `const`

Возвращает копию преобразования, повернутую на заданный `angle` (в радианах).
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование поворота `R` справа, т. е. `X * R`.
Это можно рассматривать как преобразование относительно локального кадра.

<a id="entry-adc4d297834203"></a>

### `scaled(scale: Vector2) → Transform2D`

[transform_2d.cpp, строка 221](../source/core/4ef4c0db82f902.html#f28)

Модификаторы `const`

Возвращает копию преобразования, масштабированную заданным коэффициентом `scale`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее масштабирующее преобразование `S` слева, т. е. `S * X`.
Это можно рассматривать как преобразование относительно глобального/родительского кадра.

<a id="entry-539b19c40ffd04"></a>

### `scaled_local(scale: Vector2) → Transform2D`

[transform_2d.cpp, строка 228](../source/core/4ef4c0db82f902.html#f29)

Модификаторы `const`

Возвращает копию преобразования, масштабированную заданным коэффициентом `scale`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее масштабирующее преобразование `S` справа, т. е. `X * S`.
Это можно рассматривать как преобразование относительно локального кадра.

<a id="entry-b958a061911eae"></a>

### `translated(offset: Vector2) → Transform2D`

[transform_2d.cpp, строка 239](../source/core/4ef4c0db82f902.html#f31)

Модификаторы `const`

Возвращает копию преобразования, переведенную на заданное `offset`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование перевода `T` слева, т. е. `T * X`.
Это можно рассматривать как преобразование относительно глобального/родительского фрейма.

<a id="entry-9410d7479a54b2"></a>

### `translated_local(offset: Vector2) → Transform2D`

[transform_2d.cpp, строка 244](../source/core/4ef4c0db82f902.html#f32)

Модификаторы `const`

Возвращает копию преобразования, переведенную на заданное `offset`.
Этот метод является оптимизированной версией умножения заданного преобразования `X` на соответствующее преобразование перевода `T` справа, т. е. `X * T`.
Это можно рассматривать как преобразование относительно локального фрейма.

## Конструкторы

<a id="entry-af7676850b3265"></a>

### `Transform2D() → Transform2D`

[transform_2d.cpp, строка 97](../source/core/4ef4c0db82f902.html#f9) · [transform_2d.cpp, строка 107](../source/core/4ef4c0db82f902.html#f10) · [transform_2d.h, строка 138](../source/core/7ed534847174e3.html#f6) · [transform_2d.h, строка 145](../source/core/7ed534847174e3.html#f7) · [Transform2D.cs, строка 393](../source/modules/7689dd3c2c57da.html#f16) · [Transform2D.cs, строка 410](../source/modules/7689dd3c2c57da.html#f17) · [Transform2D.cs, строка 423](../source/modules/7689dd3c2c57da.html#f18) · [Transform2D.cs, строка 441](../source/modules/7689dd3c2c57da.html#f19)

Создает [Transform2D](type-Transform2D.md), идентичный `IDENTITY`.
**Примечание:** В C# это создает [Transform2D](type-Transform2D.md), все компоненты которого установлены в `Vector2.ZERO`.

<a id="entry-3e93ab2a7d9846"></a>

### `Transform2D(from: Transform2D) → Transform2D`

[transform_2d.cpp, строка 97](../source/core/4ef4c0db82f902.html#f9) · [transform_2d.cpp, строка 107](../source/core/4ef4c0db82f902.html#f10) · [transform_2d.h, строка 138](../source/core/7ed534847174e3.html#f6) · [transform_2d.h, строка 145](../source/core/7ed534847174e3.html#f7) · [Transform2D.cs, строка 393](../source/modules/7689dd3c2c57da.html#f16) · [Transform2D.cs, строка 410](../source/modules/7689dd3c2c57da.html#f17) · [Transform2D.cs, строка 423](../source/modules/7689dd3c2c57da.html#f18) · [Transform2D.cs, строка 441](../source/modules/7689dd3c2c57da.html#f19)

Создает [Transform2D](type-Transform2D.md) как копию заданного [Transform2D](type-Transform2D.md).

<a id="entry-825a6823f9118c"></a>

### `Transform2D(rotation: float, position: Vector2) → Transform2D`

[transform_2d.cpp, строка 97](../source/core/4ef4c0db82f902.html#f9) · [transform_2d.cpp, строка 107](../source/core/4ef4c0db82f902.html#f10) · [transform_2d.h, строка 138](../source/core/7ed534847174e3.html#f6) · [transform_2d.h, строка 145](../source/core/7ed534847174e3.html#f7) · [Transform2D.cs, строка 393](../source/modules/7689dd3c2c57da.html#f16) · [Transform2D.cs, строка 410](../source/modules/7689dd3c2c57da.html#f17) · [Transform2D.cs, строка 423](../source/modules/7689dd3c2c57da.html#f18) · [Transform2D.cs, строка 441](../source/modules/7689dd3c2c57da.html#f19)

Создает [Transform2D](type-Transform2D.md) по заданному углу (в радианах) и положению.

<a id="entry-83b0c8fc312b9d"></a>

### `Transform2D(rotation: float, scale: Vector2, skew: float, position: Vector2) → Transform2D`

[transform_2d.cpp, строка 97](../source/core/4ef4c0db82f902.html#f9) · [transform_2d.cpp, строка 107](../source/core/4ef4c0db82f902.html#f10) · [transform_2d.h, строка 138](../source/core/7ed534847174e3.html#f6) · [transform_2d.h, строка 145](../source/core/7ed534847174e3.html#f7) · [Transform2D.cs, строка 393](../source/modules/7689dd3c2c57da.html#f16) · [Transform2D.cs, строка 410](../source/modules/7689dd3c2c57da.html#f17) · [Transform2D.cs, строка 423](../source/modules/7689dd3c2c57da.html#f18) · [Transform2D.cs, строка 441](../source/modules/7689dd3c2c57da.html#f19)

Создает [Transform2D](type-Transform2D.md) по заданному углу (в радианах), масштабу, наклону (в радианах) и положению.

<a id="entry-b0df1ca81fd52a"></a>

### `Transform2D(x_axis: Vector2, y_axis: Vector2, origin: Vector2) → Transform2D`

[transform_2d.cpp, строка 97](../source/core/4ef4c0db82f902.html#f9) · [transform_2d.cpp, строка 107](../source/core/4ef4c0db82f902.html#f10) · [transform_2d.h, строка 138](../source/core/7ed534847174e3.html#f6) · [transform_2d.h, строка 145](../source/core/7ed534847174e3.html#f7) · [Transform2D.cs, строка 393](../source/modules/7689dd3c2c57da.html#f16) · [Transform2D.cs, строка 410](../source/modules/7689dd3c2c57da.html#f17) · [Transform2D.cs, строка 423](../source/modules/7689dd3c2c57da.html#f18) · [Transform2D.cs, строка 441](../source/modules/7689dd3c2c57da.html#f19)

Создает [Transform2D](type-Transform2D.md) из 3 значений [Vector2](type-Vector2.md), представляющих `x`, `y` и `origin` (три столбца матрицы).

## Операторы

<a id="entry-7eb433d86ca840"></a>

### `operator !=(right: Transform2D) → bool`

Возвращает `true`, если компоненты обоих преобразований не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-5b41d80dcef5a7"></a>

### `operator *(right: PackedVector2Array) → PackedVector2Array`

Преобразует (умножает) каждый элемент [Vector2](type-Vector2.md) заданного [PackedVector2Array](type-PackedVector2Array.md) на эту матрицу преобразования.
На больших массивах эта операция выполняется намного быстрее, чем преобразование каждого [Vector2](type-Vector2.md) по отдельности.

<a id="entry-38ed22be8a5e3e"></a>

### `operator *(right: Rect2) → Rect2`

Преобразует (умножает) [Rect2](type-Rect2.md) на эту матрицу преобразования.

<a id="entry-109e11a545bf60"></a>

### `operator *(right: Transform2D) → Transform2D`

Преобразует (умножает) это преобразование на преобразование `right`.
Это операция, выполняемая между родительским и дочерним узлами [CanvasItem](type-CanvasItem.md).
**Примечание:** Если вам нужно изменить только один атрибут этого преобразования, рассмотрите возможность использования одного из следующих методов:
- Для перевода см. `translate` или `translate_local`.
- Для поворота см. `rotated` или `rotated_local`.
- Для масштабирования см. `scaled` или `scaled_local`.

<a id="entry-95cbe0fc234a81"></a>

### `operator *(right: Vector2) → Vector2`

Преобразует (умножает) [Vector2](type-Vector2.md) на эту матрицу преобразования.

<a id="entry-15ceb6129b371a"></a>

### `operator *(right: float) → Transform2D`

Умножает все компоненты [Transform2D](type-Transform2D.md) на заданный [float](type-float.md), включая `origin`. Это равномерно влияет на масштаб преобразования.

<a id="entry-333d038a24d79c"></a>

### `operator *(right: int) → Transform2D`

Умножает все компоненты [Transform2D](type-Transform2D.md) на заданное [int](type-int.md), включая `origin`. Это равномерно влияет на масштаб преобразования.

<a id="entry-6c837b0c071801"></a>

### `operator /(right: float) → Transform2D`

Делит все компоненты [Transform2D](type-Transform2D.md) на заданный [float](type-float.md), включая `origin`. Это равномерно влияет на масштаб преобразования.

<a id="entry-c46610ec2ed78f"></a>

### `operator /(right: int) → Transform2D`

Делит все компоненты [Transform2D](type-Transform2D.md) на заданное [int](type-int.md), включая `origin`. Это равномерно влияет на масштаб преобразования.

<a id="entry-fda80ba1417415"></a>

### `operator ==(right: Transform2D) → bool`

Возвращает `true`, если компоненты обоих преобразований в точности равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx` вместо этого, что более надежно.

<a id="entry-1fffd6196597e9"></a>

### `operator [](index: int) → Vector2`

Доступ к каждой оси (столбцу) этого преобразования по их индексу. Индекс `0` совпадает с `x`, индекс `1` совпадает с `y`, а индекс `2` совпадает с `origin`.

## Свойства

<a id="entry-e9d6188e0c860c"></a>

### `origin`

Тип `Vector2` · По умолчанию `Vector2(0, 0)`

Смещение перевода этого преобразования и столбец `2` матрицы. В двумерном пространстве это можно рассматривать как позицию.

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `Vector2` · По умолчанию `Vector2(1, 0)`

Ось X базиса преобразования и столбец `0` матрицы. В сочетании с `y` это представляет поворот, масштаб и наклон преобразования.
В тождественном преобразовании этот вектор указывает вправо (`Vector2.RIGHT`).

<a id="entry-83814e80aea034"></a>

### `y`

Тип `Vector2` · По умолчанию `Vector2(0, 1)`

Ось Y базиса преобразования и столбец `1` матрицы. В сочетании с `x` это представляет поворот, масштаб и наклон преобразования.
В тождественном преобразовании этот вектор указывает вниз (`Vector2.DOWN`).

## Константы и перечисления

<a id="entry-867ad049211954"></a>

### `IDENTITY`

Значение `Transform2D(1, 0, 0, 1, 0, 0)`

Тождество [Transform2D](type-Transform2D.md). Это преобразование без перемещения, без вращения и масштабом `Vector2.ONE`. Это также означает, что:
- `x` указывает вправо (`Vector2.RIGHT`);
- `y` указывает вниз (`Vector2.DOWN`).


```
var transform = Transform2D.IDENTITY
print("| X | Y | Origin")
print("| %.f | %.f | %.f" % [transform.x.x, transform.y.x, transform.origin.x])
print("| %.f | %.f | %.f" % [transform.x.y, transform.y.y, transform.origin.y])
# Prints:
# | X | Y | Origin
# | 1 | 0 | 0
# | 0 | 1 | 0
```


Если [Vector2](type-Vector2.md), [Rect2](type-Rect2.md), [PackedVector2Array](type-PackedVector2Array.md) или другой [Transform2D](type-Transform2D.md) преобразуется (умножается) этой константой, то преобразование не происходит.
**Примечание:** В GDScript эта константа эквивалентна созданию `Transform2D` без каких-либо аргументов. Ее можно использовать для того, чтобы сделать ваш код более понятным и для согласованности с C#.

<a id="entry-b9e2069a49e4f9"></a>

### `FLIP_X`

Значение `Transform2D(-1, 0, 0, 1, 0, 0)`

Когда любое преобразование умножается на `FLIP_X`, оно инвертирует все компоненты оси `x` (столбец X).
Когда `FLIP_X` умножается на любое преобразование, оно инвертирует компонент `Vector2.x` всех осей (строка X).

<a id="entry-7d9c3632326f4a"></a>

### `FLIP_Y`

Значение `Transform2D(1, 0, 0, -1, 0, 0)`

Когда любое преобразование умножается на `FLIP_Y`, оно инвертирует все компоненты оси `y` (столбец Y).
Когда `FLIP_Y` умножается на любое преобразование, оно инвертирует компонент `Vector2.y` всех осей (строка Y).

## Реализация в исходниках

- [core/math/transform_2d.cpp](../source/core/4ef4c0db82f902.html)
- [core/math/transform_2d.h](../source/core/7ed534847174e3.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `Vector2`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Transform2D == Variant → bool`
- `Transform2D != Variant → bool`
- `Transform2D not  → bool`
- `Transform2D * int → Transform2D`
- `Transform2D / int → Transform2D`
- `Transform2D * float → Transform2D`
- `Transform2D / float → Transform2D`
- `Transform2D * Vector2 → Vector2`
- `Transform2D * Rect2 → Rect2`
- `Transform2D == Transform2D → bool`
- `Transform2D != Transform2D → bool`
- `Transform2D * Transform2D → Transform2D`
- `Transform2D in Dictionary → bool`
- `Transform2D in Array → bool`
- `Transform2D * PackedVector2Array → PackedVector2Array`
- Конструктор ABI №0 · `Transform2D()`
- Конструктор ABI №1 · `Transform2D(from: Transform2D)`
- Конструктор ABI №2 · `Transform2D(rotation: float, position: Vector2)`
- Конструктор ABI №3 · `Transform2D(rotation: float, scale: Vector2, skew: float, position: Vector2)`
- Конструктор ABI №4 · `Transform2D(x_axis: Vector2, y_axis: Vector2, origin: Vector2)`
