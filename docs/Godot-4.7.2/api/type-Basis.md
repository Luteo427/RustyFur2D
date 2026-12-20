# Basis

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Basis.xml)

Матрица 3×3 для представления трехмерного вращения и масштаба.

Встроенный тип [Variant](type-Variant.md) [Basis](type-Basis.md) — это [матрица](https://en.wikipedia.org/wiki/Matrix_(mathematics)) размером 3×3, используемая для представления вращения, масштаба и сдвига в 3D. Она часто используется в [Transform3D](type-Transform3D.md).
[Basis](type-Basis.md) состоит из 3 векторов осей, каждый из которых представляет столбец матрицы: `x`, `y` и `z`. Длина каждой оси (`Vector3.length`) влияет на масштаб базиса, а направление всех осей влияет на вращение. Обычно эти оси перпендикулярны друг другу. Однако при повороте любой оси по отдельности базис становится сдвинутым. Применение сдвинутого базиса к 3D-модели приведет к тому, что модель будет выглядеть искаженной.
[Basis](type-Basis.md) является:
- **Ортогональным**, если его оси перпендикулярны друг другу.
- **Нормализованным**, если длина каждой оси равна `1.0`.
- **Равномерным**, если все оси имеют одинаковую длину (см. `get_scale`).
- **Ортонормальным**, если он одновременно ортогонален и нормализован, что позволяет ему представлять только вращения (см. `orthonormalized`).
- **Конформным**, если он одновременно ортогонален и равномерен, что гарантирует отсутствие искажений.
Для общего введения см. учебник [Матрицы и преобразования](../manual/tutorials/math/matrices_and_transforms.html).
**Примечание:** Godot использует [правостороннюю систему координат](https://en.wikipedia.org/wiki/Right-hand_rule), что является общепринятым стандартом. Для направлений соглашение для встроенных типов, таких как [Camera3D](type-Camera3D.md), заключается в том, что -Z указывает вперёд (+X — вправо, +Y — вверх, а +Z — назад). Другие объекты могут использовать другие соглашения о направлении. Для получения дополнительной информации см. [Соглашения о направлении 3D-активов](../manual/tutorials/assets_pipeline/importing_3d_scenes/model_export_considerations.html#d-asset-direction-conventions).
**Примечание:** Базисные матрицы представлены в порядке [column-major](https://www.mindcontrol.org/~hplus/graphics/matrix-layout.html), что совпадает с порядком OpenGL. Однако внутри они хранятся в порядке row-major, что совпадает с порядком DirectX.
**Примечание:** В логическом контексте базис будет оцениваться как `false`, если он равен `IDENTITY`. В противном случае базис всегда будет оцениваться как `true`.

## Руководства

- [Math documentation index](../manual/tutorials/math/index.html)
- [Matrices and transforms](../manual/tutorials/math/matrices_and_transforms.html)
- [Using 3D transforms](../manual/tutorials/3d/using_transforms.html)
- [Matrix Transform Demo](https://godotengine.org/asset-library/asset/2787)
- [3D Platformer Demo](https://godotengine.org/asset-library/asset/2748)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)
- [2.5D Game Demo](https://godotengine.org/asset-library/asset/2783)

## Методы

<a id="entry-570942ff305b4d"></a>

### `determinant() → float`

[basis.h, строка 350](../source/core/a26beee1304712.html#f47)

Модификаторы `const`

Возвращает [](https://en.wikipedia.org/wiki/Определитель) матрицы этого базиса. В высшей математике это число можно использовать для определения нескольких атрибутов:
- Если определитель равен точно `0.0`, базис необратим (см. `inverse`).
- Если определитель — отрицательное число, базис представляет собой отрицательный масштаб.
**Примечание:** Если масштаб базиса одинаков для всех осей, его определитель всегда равен этому масштабу в степени 3.

<a id="entry-661b6e7ae8fe04"></a>

### `from_euler(euler: Vector3, order: int = 2) → Basis`

[basis.h, строка 85](../source/core/a26beee1304712.html#f2)

Модификаторы `static`

Создает новый [Basis](type-Basis.md), который представляет собой только вращение относительно заданного [Vector3](type-Vector3.md) [Углов Эйлера](https://en.wikipedia.org/wiki/Euler_angles) в радианах.
- `Vector3.x` должен содержать угол вокруг оси `x` (тангаж);
- `Vector3.y` должен содержать угол вокруг оси `y` (рыскание);
- `Vector3.z` должен содержать угол вокруг оси `z` (крен).



```gdscript
# Создает базис, ось Z которого направлена вниз.
var my_basis = Basis.from_euler(Vector3(TAU / 4, 0, 0))

print(my_basis.z) # Выводит (0.0, -1.0, 0.0)
```




```csharp
// Создает базис, ось Z которого направлена вниз.
var myBasis = Basis.FromEuler(new Vector3(Mathf.Tau / 4.0f, 0.0f, 0.0f));

GD.Print(myBasis.Z); // Выводит (0, -1, 0)
```



Порядок каждого последующего вращения можно изменить с помощью `order` (см. константы `EulerOrder`). В Godot углы Эйлера всегда используют внутренний порядок. По умолчанию используется внутренняя конвенция YXZ (`EULER_ORDER_YXZ`): базис сначала вращается вокруг локальной оси Y (рыскание), затем вокруг локальной оси X (тангаж) и, наконец, вокруг локальной оси Z (крен). При использовании противоположного метода `get_euler` для разложения вращения этот порядок меняется на обратный.

<a id="entry-c4996b6877a461"></a>

### `from_scale(scale: Vector3) → Basis`

[basis.cpp, строка 229](../source/core/3ff26d4fa4b9d2.html#f16)

Модификаторы `static`

Создает новый [Basis](type-Basis.md), который представляет только масштаб, без вращения или сдвига, из заданного вектора `scale`.



```gdscript
var my_basis = Basis.from_scale(Vector3(2, 4, 8))

print(my_basis.x) # Выводит (2.0, 0.0, 0.0)
print(my_basis.y) # Выводит (0.0, 4.0, 0.0)
print(my_basis.z) # Выводит (0.0, 0.0, 8.0)
```




```csharp
var myBasis = Basis.FromScale(new Vector3(2.0f, 4.0f, 8.0f));

GD.Print(myBasis.X); // Выводит (2, 0, 0)
GD.Print(myBasis.Y); // Выводит (0, 4, 0)
GD.Print(myBasis.Z); // Выводит (0, 0, 8)
```



**Примечание:** В линейной алгебре матрица этого базиса также известна как [диагональная матрица](https://en.wikipedia.org/wiki/Diagonal_matrix).

<a id="entry-439ed2f73db9b7"></a>

### `get_euler(order: int = 2) → Vector3`

[basis.cpp, строка 456](../source/core/3ff26d4fa4b9d2.html#f41)

Модификаторы `const`

Возвращает вращение базиса в виде [Vector3](type-Vector3.md) углов Эйлера в радианах. Возвращаемое значение:
- `Vector3.x` содержит угол вокруг оси `x` (тангаж);
- `Vector3.y` содержит угол вокруг оси `y` (рыскание);
- `Vector3.z` содержит угол вокруг оси `z` (крен).
Порядок каждого последующего вращения можно изменить с помощью `order` (см. константы `EulerOrder`). В Godot углы Эйлера всегда используют внутренний порядок. По умолчанию используется внутренняя конвенция YXZ (`EULER_ORDER_YXZ`): поскольку мы разлагаем, сначала вычисляется локальная Z (крен), затем локальная X (тангаж) и, наконец, локальная Y (рыскание). При использовании противоположного метода `from_euler` для построения вращения порядок меняется на обратный.
**Примечание:** Для корректного возврата этого метода базис должен быть *ортонормированным* (см. `orthonormalized`).
**Примечание:** Углы Эйлера гораздо более интуитивно понятны, но не подходят для 3D-математики. Поэтому рекомендуется использовать метод `get_rotation_quaternion`, который возвращает [Quaternion](type-Quaternion.md).
**Примечание:** В панели инспектора вращение базиса часто отображается в углах Эйлера (в градусах), как это происходит со свойством `Node3D.rotation`.

<a id="entry-f94cc0797f5cb8"></a>

### `get_rotation_quaternion() → Quaternion`

[basis.cpp, строка 400](../source/core/3ff26d4fa4b9d2.html#f37)

Модификаторы `const`

Возвращает вращение этого базиса как [Quaternion](type-Quaternion.md).
**Примечание:** Кватернионы гораздо больше подходят для 3D-математики, но менее интуитивно понятны. Для пользовательских интерфейсов рассмотрите возможность использования метода `get_euler`, который возвращает углы Эйлера.

<a id="entry-c03292cd4f3258"></a>

### `get_scale() → Vector3`

[basis.cpp, строка 301](../source/core/3ff26d4fa4b9d2.html#f26)

Модификаторы `const`

Возвращает длину каждой оси этого базиса как [Vector3](type-Vector3.md). Если базис не сдвинут, это значение является коэффициентом масштабирования. Оно не зависит от вращения.



```gdscript
var my_basis = Basis(
	Vector3(2, 0, 0),
	Vector3(0, 4, 0),
	Vector3(0, 0, 8)
)
# При любом повороте Базиса его масштаб сохраняется.
my_basis = my_basis.rotated(Vector3.UP, TAU / 2)
my_basis = my_basis.rotated(Vector3.RIGHT, TAU / 4)

print(my_basis.get_scale()) # Выводит (2.0, 4.0, 8.0)
```




```csharp
var myBasis = new Basis(
	Vector3(2.0f, 0.0f, 0.0f),
	Vector3(0.0f, 4.0f, 0.0f),
	Vector3(0.0f, 0.0f, 8.0f)
);
// При любом повороте Базиса его масштаб сохраняется.
myBasis = myBasis.Rotated(Vector3.Up, Mathf.Tau / 2.0f);
myBasis = myBasis.Rotated(Vector3.Right, Mathf.Tau / 4.0f);

GD.Print(myBasis.Scale); // Выводит (2, 4, 8)
```



**Примечание:** Если значение, возвращаемое `determinant`, отрицательное, масштаб также будет отрицательным.

<a id="entry-7715c40e8654bf"></a>

### `inverse() → Basis`

[basis.cpp, строка 211](../source/core/3ff26d4fa4b9d2.html#f13)

Модификаторы `const`

Возвращает [обратную матрицу данного базиса](https://en.wikipedia.org/wiki/Invertible_matrix).

<a id="entry-3194c23ec0ed3b"></a>

### `is_conformal() → bool`

[basis.cpp, строка 113](../source/core/3ff26d4fa4b9d2.html#f8)

Модификаторы `const`

Возвращает `true`, если этот базис конформный. Конформный базис является как *ортогональным* (оси перпендикулярны друг другу), так и *равномерным* (оси имеют одинаковую длину). Этот метод может быть особенно полезен при физических расчетах.

<a id="entry-182635afd73e5c"></a>

### `is_equal_approx(b: Basis) → bool`

[basis.cpp, строка 697](../source/core/3ff26d4fa4b9d2.html#f43)

Модификаторы `const`

Возвращает `true`, если этот базис и `b` приблизительно равны, вызывая `@GlobalScope.is_equal_approx` для всех компонентов вектора.

<a id="entry-2ede7db009884c"></a>

### `is_finite() → bool`

[basis.cpp, строка 705](../source/core/3ff26d4fa4b9d2.html#f45)

Модификаторы `const`

Возвращает `true`, если этот базис конечен, вызывая `@GlobalScope.is_finite` для всех компонентов вектора.

<a id="entry-9a43d5a016bf4b"></a>

### `is_orthonormal() → bool`

[basis.cpp, строка 104](../source/core/3ff26d4fa4b9d2.html#f7)

Модификаторы `const`

Возвращает `true`, если этот базис ортонормирован. Ортонормированный базис является одновременно *ортогональным* (оси перпендикулярны друг другу) и *нормированным* (длина каждой оси равна `1.0`). Этот метод может быть особенно полезен при физических расчетах.

<a id="entry-477b5de3d01408"></a>

### `looking_at(target: Vector3, up: Vector3 = Vector3(0, 1, 0), use_model_front: bool = false) → Basis`

[basis.cpp, строка 1034](../source/core/3ff26d4fa4b9d2.html#f58)

Модификаторы `static`

Создает новый [Basis](type-Basis.md) с поворотом таким образом, что прямая ось (-Z) указывает на позицию `target`.
По умолчанию ось -Z (камера вперед) рассматривается как прямая (подразумевается, что +X находится справа). Если `use_model_front` равно `true`, ось +Z (ассет спереди) рассматривается как прямая (подразумевается, что +X находится слева) и указывает на позицию `target`.
Верхняя ось (+Y) указывает как можно ближе к вектору `up`, оставаясь перпендикулярной прямой оси. Возвращаемый базис ортонормализован (см. `orthonormalized`).
`target` и `up` не могут быть `Vector3.ZERO` и не должны быть коллинеарными, чтобы избежать непреднамеренного поворота вокруг локальной оси Z.

<a id="entry-9098973a85669e"></a>

### `orthonormalized() → Basis`

[basis.cpp, строка 75](../source/core/3ff26d4fa4b9d2.html#f3)

Модификаторы `const`

Возвращает ортонормированную версию этого базиса. Ортонормированный базис является как *ортогональным* (оси перпендикулярны друг другу), так и *нормализованным* (оси имеют длину `1.0`), что также означает, что он может представлять только поворот.
Часто бывает полезно вызывать этот метод, чтобы избежать ошибок округления на основе поворота:



```gdscript
# Вращайте этот Node3D каждый кадр.
func _process(delta):
	basis = basis.rotated(Vector3.UP, TAU * delta)
	basis = basis.rotated(Vector3.RIGHT, TAU * delta)
	basis = basis.orthonormalized()
```




```csharp
// Вращайте этот Node3D каждый кадр.
public override void _Process(double delta)
{
	Basis = Basis.Rotated(Vector3.Up, Mathf.Tau * (float)delta)
			.Rotated(Vector3.Right, Mathf.Tau * (float)delta)
			.Orthonormalized();
}
```

<a id="entry-3ede2929447b66"></a>

### `rotated(axis: Vector3, angle: float) → Basis`

[basis.cpp, строка 352](../source/core/3ff26d4fa4b9d2.html#f28) · [basis.cpp, строка 370](../source/core/3ff26d4fa4b9d2.html#f32) · [basis.cpp, строка 378](../source/core/3ff26d4fa4b9d2.html#f34)

Модификаторы `const`

Возвращает копию этого базиса, повернутую вокруг заданной `axis` на заданный `angle` (в радианах). 
`axis` должен быть нормализованным вектором (см. `Vector3.normalized`). Если `angle` положительный, базис поворачивается против часовой стрелки вокруг оси.



```gdscript
var my_basis = Basis.IDENTITY
var angle = TAU / 2

my_basis = my_basis.rotated(Vector3.UP, angle)    # Вращение вокруг вертикальной оси (рыскание).
my_basis = my_basis.rotated(Vector3.RIGHT, angle) # Вращение вокруг правой оси (тангаж).
my_basis = my_basis.rotated(Vector3.BACK, angle)  # Вращение вокруг задней оси (крен).
```




```csharp
var myBasis = Basis.Identity;
var angle = Mathf.Tau / 2.0f;

myBasis = myBasis.Rotated(Vector3.Up, angle);    // Вращение вокруг вертикальной оси (рыскание).
myBasis = myBasis.Rotated(Vector3.Right, angle); // Вращение вокруг правой оси (тангаж).
myBasis = myBasis.Rotated(Vector3.Back, angle);  // Вращение вокруг задней оси (крен).
```

<a id="entry-861cd864d7c964"></a>

### `scaled(scale: Vector3) → Basis`

[basis.cpp, строка 241](../source/core/3ff26d4fa4b9d2.html#f18)

Модификаторы `const`

Возвращает этот базис с компонентами каждой оси, масштабированными по заданным компонентам `scale`.
Строки матрицы базиса умножаются на компоненты `scale`. Эта операция является глобальной шкалой (относительно родителя).



```gdscript
var my_basis = Basis(
	Vector3(1, 1, 1),
	Vector3(2, 2, 2),
	Vector3(3, 3, 3)
)
my_basis = my_basis.scaled(Vector3(0, 2, -2))

print(my_basis.x) # Выводит (0.0, 2.0, -2.0)
print(my_basis.y) # Выводит (0.0, 4.0, -4.0)
print(my_basis.z) # Выводит (0.0, 6.0, -6.0)
```




```csharp
var myBasis = new Basis(
	new Vector3(1.0f, 1.0f, 1.0f),
	new Vector3(2.0f, 2.0f, 2.0f),
	new Vector3(3.0f, 3.0f, 3.0f)
);
myBasis = myBasis.Scaled(new Vector3(0.0f, 2.0f, -2.0f));

GD.Print(myBasis.X); // Выводит (0, 2, -2)
GD.Print(myBasis.Y); // Выводит (0, 4, -4)
GD.Print(myBasis.Z); // Выводит (0, 6, -6)
```

<a id="entry-ce8e10b963280c"></a>

### `scaled_local(scale: Vector3) → Basis`

[basis.cpp, строка 282](../source/core/3ff26d4fa4b9d2.html#f23)

Модификаторы `const`

Возвращает этот базис, где каждая ось масштабирована по соответствующему компоненту в заданном `scale`.
Столбцы базисной матрицы умножаются на компоненты `scale`. Эта операция является локальной (относительной) шкалой.



```gdscript
var my_basis = Basis(
    Vector3(1, 1, 1),
    Vector3(2, 2, 2),
    Vector3(3, 3, 3)
)
my_basis = my_basis.scaled_local(Vector3(0, 2, -2))

print(my_basis.x) # Выводит (0.0, 0.0, 0.0)
print(my_basis.y) # Выводит (4.0, 4.0, 4.0)
print(my_basis.z) # Выводит (-6.0, -6.0, -6.0)
```




```csharp
var myBasis = new Basis(
    new Vector3(1.0f, 1.0f, 1.0f),
    new Vector3(2.0f, 2.0f, 2.0f),
    new Vector3(3.0f, 3.0f, 3.0f)
);
myBasis = myBasis.ScaledLocal(new Vector3(0.0f, 2.0f, -2.0f));

GD.Print(myBasis.X); // Выводит (0, 0, 0)
GD.Print(myBasis.Y); // Выводит (4, 4, 4)
GD.Print(myBasis.Z); // Выводит (-6, -6, -6)
```

<a id="entry-11cff5cb3b5765"></a>

### `slerp(to: Basis, weight: float) → Basis`

[basis.cpp, строка 911](../source/core/3ff26d4fa4b9d2.html#f56)

Модификаторы `const` · keywords `interpolate`

Выполняет сферически-линейную интерполяцию с базисом `to`, заданным `weight`. И этот базис, и `to` должны представлять поворот.
**Пример:** Плавно повернуть [Node3D](type-Node3D.md) к целевому базису с течением времени с [Tween](type-Tween.md):


```
var start_basis = Basis.IDENTITY
var target_basis = Basis.IDENTITY.rotated(Vector3.UP, TAU / 2)

func _ready():
	create_tween().tween_method(interpolate, 0.0, 1.0, 5.0).set_trans(Tween.TRANS_EXPO)

func interpolate(weight):
	basis = start_basis.slerp(target_basis, weight)
```

<a id="entry-50f9001a1874e0"></a>

### `tdotx(with: Vector3) → float`

[basis.h, строка 116](../source/core/a26beee1304712.html#f3)

Модификаторы `const`

Возвращает транспонированное скалярное произведение между `with` и осью `x` (см. `transposed`). 
Это эквивалентно `basis.x.dot(vector)`.

<a id="entry-c440617e9eaba7"></a>

### `tdoty(with: Vector3) → float`

[basis.h, строка 119](../source/core/a26beee1304712.html#f4)

Модификаторы `const`

Возвращает транспонированное скалярное произведение между `with` и осью `y` (см. `transposed`).
Это эквивалентно `basis.y.dot(vector)`.

<a id="entry-fc1f5a9b45b3ea"></a>

### `tdotz(with: Vector3) → float`

[basis.h, строка 122](../source/core/a26beee1304712.html#f5)

Модификаторы `const`

Возвращает транспонированное скалярное произведение между `with` и осью `z` (см. `transposed`). 
Это эквивалентно `basis.z.dot(vector)`.

<a id="entry-4263bfe81924ad"></a>

### `transposed() → Basis`

[basis.cpp, строка 223](../source/core/3ff26d4fa4b9d2.html#f15)

Модификаторы `const`

Возвращает транспонированную версию этого базиса. Это превращает столбцы матрицы базиса в строки, а ее строки в столбцы.



```gdscript
var my_basis = Basis(
	Vector3(1, 2, 3),
	Vector3(4, 5, 6),
	Vector3(7, 8, 9)
)
my_basis = my_basis.transposed()

print(my_basis.x) # Выводит (1.0, 4.0, 7.0)
print(my_basis.y) # Выводит (2.0, 5.0, 8.0)
print(my_basis.z) # Выводит (3.0, 6.0, 9.0)
```




```csharp
var myBasis = new Basis(
	new Vector3(1.0f, 2.0f, 3.0f),
	new Vector3(4.0f, 5.0f, 6.0f),
	new Vector3(7.0f, 8.0f, 9.0f)
);
myBasis = myBasis.Transposed();

GD.Print(myBasis.X); // Выводит (1, 4, 7)
GD.Print(myBasis.Y); // Выводит (2, 5, 8)
GD.Print(myBasis.Z); // Выводит (3, 6, 9)
```

## Конструкторы

<a id="entry-31427bcd8e1256"></a>

### `Basis() → Basis`

[basis.h, строка 211](../source/core/a26beee1304712.html#f13) · [basis.h, строка 233](../source/core/a26beee1304712.html#f15) · [basis.h, строка 234](../source/core/a26beee1304712.html#f16) · [basis.h, строка 236](../source/core/a26beee1304712.html#f17) · [basis.h, строка 237](../source/core/a26beee1304712.html#f18) · [basis.h, строка 240](../source/core/a26beee1304712.html#f19) · [Basis.cs, строка 861](../source/modules/a5a74f8534b59b.html#f21) · [Basis.cs, строка 889](../source/modules/a5a74f8534b59b.html#f22) · [Basis.cs, строка 922](../source/modules/a5a74f8534b59b.html#f23) · [Basis.cs, строка 947](../source/modules/a5a74f8534b59b.html#f24)

Создает [Basis](type-Basis.md), идентичный `IDENTITY`.
**Примечание:** В C# это создает [Basis](type-Basis.md), все компоненты которого установлены в `Vector3.ZERO`.

<a id="entry-fe8edbb311a551"></a>

### `Basis(from: Basis) → Basis`

[basis.h, строка 211](../source/core/a26beee1304712.html#f13) · [basis.h, строка 233](../source/core/a26beee1304712.html#f15) · [basis.h, строка 234](../source/core/a26beee1304712.html#f16) · [basis.h, строка 236](../source/core/a26beee1304712.html#f17) · [basis.h, строка 237](../source/core/a26beee1304712.html#f18) · [basis.h, строка 240](../source/core/a26beee1304712.html#f19) · [Basis.cs, строка 861](../source/modules/a5a74f8534b59b.html#f21) · [Basis.cs, строка 889](../source/modules/a5a74f8534b59b.html#f22) · [Basis.cs, строка 922](../source/modules/a5a74f8534b59b.html#f23) · [Basis.cs, строка 947](../source/modules/a5a74f8534b59b.html#f24)

Создает [Basis](type-Basis.md) как копию заданного [Basis](type-Basis.md).

<a id="entry-7083f3f13d5e2b"></a>

### `Basis(axis: Vector3, angle: float) → Basis`

[basis.h, строка 211](../source/core/a26beee1304712.html#f13) · [basis.h, строка 233](../source/core/a26beee1304712.html#f15) · [basis.h, строка 234](../source/core/a26beee1304712.html#f16) · [basis.h, строка 236](../source/core/a26beee1304712.html#f17) · [basis.h, строка 237](../source/core/a26beee1304712.html#f18) · [basis.h, строка 240](../source/core/a26beee1304712.html#f19) · [Basis.cs, строка 861](../source/modules/a5a74f8534b59b.html#f21) · [Basis.cs, строка 889](../source/modules/a5a74f8534b59b.html#f22) · [Basis.cs, строка 922](../source/modules/a5a74f8534b59b.html#f23) · [Basis.cs, строка 947](../source/modules/a5a74f8534b59b.html#f24)

Создает [Basis](type-Basis.md), который представляет только вращение, повернутое вокруг `axis` на заданный `angle` в радианах. Ось должна быть нормализованным вектором.
**Примечание:** Это то же самое, что использовать `rotated` на `IDENTITY` основе. При наличии более одного угла рассмотрите возможность использования `from_euler` вместо этого.

<a id="entry-b14bbb84689000"></a>

### `Basis(from: Quaternion) → Basis`

[basis.h, строка 211](../source/core/a26beee1304712.html#f13) · [basis.h, строка 233](../source/core/a26beee1304712.html#f15) · [basis.h, строка 234](../source/core/a26beee1304712.html#f16) · [basis.h, строка 236](../source/core/a26beee1304712.html#f17) · [basis.h, строка 237](../source/core/a26beee1304712.html#f18) · [basis.h, строка 240](../source/core/a26beee1304712.html#f19) · [Basis.cs, строка 861](../source/modules/a5a74f8534b59b.html#f21) · [Basis.cs, строка 889](../source/modules/a5a74f8534b59b.html#f22) · [Basis.cs, строка 922](../source/modules/a5a74f8534b59b.html#f23) · [Basis.cs, строка 947](../source/modules/a5a74f8534b59b.html#f24)

Создает [Basis](type-Basis.md), который представляет только вращение из заданного [Quaternion](type-Quaternion.md).
**Примечание:** Кватернионы *только* хранят вращение, а не масштаб. Из-за этого преобразования из [Basis](type-Basis.md) в [Quaternion](type-Quaternion.md) не всегда могут быть обратными.

<a id="entry-5263e0459aaca0"></a>

### `Basis(x_axis: Vector3, y_axis: Vector3, z_axis: Vector3) → Basis`

[basis.h, строка 211](../source/core/a26beee1304712.html#f13) · [basis.h, строка 233](../source/core/a26beee1304712.html#f15) · [basis.h, строка 234](../source/core/a26beee1304712.html#f16) · [basis.h, строка 236](../source/core/a26beee1304712.html#f17) · [basis.h, строка 237](../source/core/a26beee1304712.html#f18) · [basis.h, строка 240](../source/core/a26beee1304712.html#f19) · [Basis.cs, строка 861](../source/modules/a5a74f8534b59b.html#f21) · [Basis.cs, строка 889](../source/modules/a5a74f8534b59b.html#f22) · [Basis.cs, строка 922](../source/modules/a5a74f8534b59b.html#f23) · [Basis.cs, строка 947](../source/modules/a5a74f8534b59b.html#f24)

Создает [Basis](type-Basis.md) из 3-х векторов осей. Это столбцы матрицы базиса.

## Операторы

<a id="entry-1d2ad9ad6be0a0"></a>

### `operator !=(right: Basis) → bool`

Возвращает `true`, если компоненты обеих матриц [Basis](type-Basis.md) не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

<a id="entry-06f919a32dce1a"></a>

### `operator *(right: Basis) → Basis`

Преобразует (умножает) базис `right` на этот базис. 
Это операция, выполняемая между родительским и дочерним [Node3D](type-Node3D.md).

<a id="entry-44578dfd0dafb8"></a>

### `operator *(right: Vector3) → Vector3`

Преобразует (умножает) вектор `right` на этот базис, возвращая [Vector3](type-Vector3.md).



```gdscript
# Базис, который меняет местами оси X/Z и удваивает масштаб.
var my_basis = Basis(Vector3(0, 2, 0), Vector3(2, 0, 0), Vector3(0, 0, 2))
print(my_basis * Vector3(1, 2, 3)) # Выводит (4.0, 2.0, 6.0)
```




```csharp
// Базис, который меняет местами оси X/Z и удваивает масштаб.
var myBasis = new Basis(new Vector3(0, 2, 0), new Vector3(2, 0, 0), new Vector3(0, 0, 2));
GD.Print(myBasis * new Vector3(1, 2, 3)); // Выводит (4, 2, 6)
```

<a id="entry-4df223fd5aaaa0"></a>

### `operator *(right: float) → Basis`

Умножает все компоненты [Basis](type-Basis.md) на заданный [float](type-float.md). Это влияет на масштаб базиса равномерно, изменяя размер всех 3 осей на значение `right`.

<a id="entry-a8fce8a98f775f"></a>

### `operator *(right: int) → Basis`

Умножает все компоненты [Basis](type-Basis.md) на заданное [int](type-int.md). Это влияет на масштаб базиса равномерно, изменяя размер всех 3 осей на значение `right`.

<a id="entry-fff5e6cb8eaf0d"></a>

### `operator /(right: float) → Basis`

Делит все компоненты [Basis](type-Basis.md) на заданный [float](type-float.md). Это влияет на масштаб базиса равномерно, изменяя размер всех 3 осей на значение `right`.

<a id="entry-761fa194689dda"></a>

### `operator /(right: int) → Basis`

Делит все компоненты [Basis](type-Basis.md) на заданное [int](type-int.md). Это влияет на масштаб базиса равномерно, изменяя размер всех 3 осей на значение `right`.

<a id="entry-7ee7306c0f3599"></a>

### `operator ==(right: Basis) → bool`

Возвращает `true`, если компоненты обеих матриц [Basis](type-Basis.md) в точности равны.
**Примечание:** Из-за ошибок точности с плавающей точкой рассмотрите возможность использования `is_equal_approx`, который более надежен.

<a id="entry-1d041e296e3fc9"></a>

### `operator [](index: int) → Vector3`

Доступ к каждой оси (столбцу) этого базиса по их индексу. Индекс `0` такой же, как `x`, индекс `1` такой же, как `y`, а индекс `2` такой же, как `z`.
**Примечание:** В C++ этот оператор обращается к строкам матрицы базиса, *не* к столбцам. Для того же поведения, что и в языках сценариев, используйте методы `set_column` и `get_column` .

## Свойства

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `Vector3` · По умолчанию `Vector3(1, 0, 0)`

Ось X базиса и столбец `0` матрицы.
На основе тождества этот вектор указывает вправо (`Vector3.RIGHT`).

<a id="entry-83814e80aea034"></a>

### `y`

Тип `Vector3` · По умолчанию `Vector3(0, 1, 0)`

Ось Y базиса и столбец `1` матрицы.
На основе тождества этот вектор направлен вверх (`Vector3.UP`).

<a id="entry-6b59cbd3bf72d9"></a>

### `z`

Тип `Vector3` · По умолчанию `Vector3(0, 0, 1)`

Ось Z базиса и столбец `2` матрицы.
На основе тождества этот вектор указывает назад (`Vector3.BACK`).

## Константы и перечисления

<a id="entry-867ad049211954"></a>

### `IDENTITY`

Значение `Basis(1, 0, 0, 0, 1, 0, 0, 0, 1)`

Тождество [Basis](type-Basis.md). Это ортонормальный базис без вращения, без сдвига и масштабом `Vector3.ONE`. Это также означает, что:
- `x` указывает вправо (`Vector3.RIGHT`);
- `y` указывает вверх (`Vector3.UP`);
- `z` указывает назад (`Vector3.BACK`).


```
var basis = Basis.IDENTITY
print("| X | Y | Z")
print("| %.f | %.f | %.f" % [basis.x.x, basis.y.x, basis.z.x])
print("| %.f | %.f | %.f" % [basis.x.y, basis.y.y, basis.z.y])
print("| %.f | %.f | %.f" % [basis.x.z, basis.y.z, basis.z.z])
# Выводит:
# | X | Y | Z
# | 1 | 0 | 0
# | 0 | 1 | 0
# | 0 | 0 | 1
```


Если [Vector3](type-Vector3.md) или другой [Basis](type-Basis.md) преобразуется (умножается) на эту константу, то преобразование не происходит.
**Примечание:** В GDScript эта константа эквивалентна созданию `Basis` без каких-либо аргументов. Ее можно использовать для того, чтобы сделать ваш код более понятным и для согласованности с C#.

<a id="entry-b9e2069a49e4f9"></a>

### `FLIP_X`

Значение `Basis(-1, 0, 0, 0, 1, 0, 0, 0, 1)`

Когда любой базис умножается на `FLIP_X`, он инвертирует все компоненты оси `x` (столбец X).
Когда `FLIP_X` умножается на любой базис, он инвертирует компонент `Vector3.x` всех осей (строка X).

<a id="entry-7d9c3632326f4a"></a>

### `FLIP_Y`

Значение `Basis(1, 0, 0, 0, -1, 0, 0, 0, 1)`

Когда любой базис умножается на `FLIP_Y`, он инвертирует все компоненты оси `y` (столбец Y).
Когда `FLIP_Y` умножается на любой базис, он инвертирует компонент `Vector3.y` всех осей (строка Y).

<a id="entry-6c52fb1c816a09"></a>

### `FLIP_Z`

Значение `Basis(1, 0, 0, 0, 1, 0, 0, 0, -1)`

Когда любой базис умножается на `FLIP_Z`, он инвертирует все компоненты оси `z` (столбец Z).
Когда `FLIP_Z` умножается на любой базис, он инвертирует компонент `Vector3.z` всех осей (строка Z).

## Реализация в исходниках

- [core/math/basis.cpp](../source/core/3ff26d4fa4b9d2.html)
- [core/math/basis.h](../source/core/a26beee1304712.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `Vector3`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Basis == Variant → bool`
- `Basis != Variant → bool`
- `Basis not  → bool`
- `Basis * int → Basis`
- `Basis / int → Basis`
- `Basis * float → Basis`
- `Basis / float → Basis`
- `Basis * Vector3 → Vector3`
- `Basis == Basis → bool`
- `Basis != Basis → bool`
- `Basis * Basis → Basis`
- `Basis in Dictionary → bool`
- `Basis in Array → bool`
- Конструктор ABI №0 · `Basis()`
- Конструктор ABI №1 · `Basis(from: Basis)`
- Конструктор ABI №2 · `Basis(from: Quaternion)`
- Конструктор ABI №3 · `Basis(axis: Vector3, angle: float)`
- Конструктор ABI №4 · `Basis(x_axis: Vector3, y_axis: Vector3, z_axis: Vector3)`
