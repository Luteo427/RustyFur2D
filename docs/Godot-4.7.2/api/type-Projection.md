# Projection

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Projection.xml)

Матрица 4×4 для трехмерных проективных преобразований.

Матрица 4×4, используемая для 3D проективных преобразований. Она может представлять такие преобразования, как сдвиг, вращение, масштабирование, сдвиг и перспективное деление. Она состоит из четырех столбцов [Vector4](type-Vector4.md).
Для чисто линейных преобразований (сдвиг, вращение и масштабирование) рекомендуется использовать [Transform3D](type-Transform3D.md), поскольку она более производительна и требует меньше памяти.
Внутри используется как матрица проекции [Camera3D](type-Camera3D.md).
**Примечание:** В булевом контексте проекция будет оцениваться как `false`, если она равна `IDENTITY`. В противном случае проекция всегда будет оцениваться как `true`.

## Методы

<a id="entry-a480bda7083ee2"></a>

### `create_depth_correction(flip_y: bool) → Projection`

[projection.cpp, строка 105](../source/core/0cb84c1b45f2b1.html#f7)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует позиции из диапазона глубины от `-1` до `1` в диапазон от `0` до `1`, и переворачивает спроецированные позиции вертикально в соответствии с `flip_y`.

<a id="entry-a0d1752696e512"></a>

### `create_fit_aabb(aabb: AABB) → Projection`

[projection.cpp, строка 159](../source/core/0cb84c1b45f2b1.html#f16)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая масштабирует заданную проекцию так, чтобы она соответствовала заданному [AABB](type-AABB.md) в пространстве проекции.

<a id="entry-9dddf443d44d10"></a>

### `create_for_hmd(eye: int, aspect: float, intraocular_dist: float, display_width: float, display_to_lens: float, oversample: float, z_near: float, z_far: float) → Projection`

[projection.cpp, строка 129](../source/core/0cb84c1b45f2b1.html#f11)

Модификаторы `static`

Создает новую [Projection](type-Projection.md) для проецирования позиций на шлем виртуальной реальности с заданным соотношением сторон X:Y, расстоянием между глазами, шириной дисплея, расстоянием до линзы, коэффициентом передискретизации и плоскостями отсечения глубины.
`eye` создает проекцию для левого глаза, если установлено значение 1, или для правого глаза, если установлено значение 2.

<a id="entry-09eb2570460927"></a>

### `create_frustum(left: float, right: float, bottom: float, top: float, z_near: float, z_far: float) → Projection`

[projection.cpp, строка 147](../source/core/0cb84c1b45f2b1.html#f14)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует положения в усеченной пирамиде с заданными плоскостями отсечения.

<a id="entry-123997c5385796"></a>

### `create_frustum_aspect(size: float, aspect: float, offset: Vector2, z_near: float, z_far: float, flip_fov: bool = false) → Projection`

[projection.cpp, строка 153](../source/core/0cb84c1b45f2b1.html#f15)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует позиции в усеченном пространстве с заданным размером, соотношением сторон X:Y, смещением и плоскостями отсечения.
`flip_fov` определяет, переворачивается ли поле зрения проекции по диагонали.

<a id="entry-ae3065901bfc5f"></a>

### `create_light_atlas_rect(rect: Rect2) → Projection`

[projection.cpp, строка 111](../source/core/0cb84c1b45f2b1.html#f8)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует позиции в заданный [Rect2](type-Rect2.md).

<a id="entry-6c9826f7fcaa3a"></a>

### `create_orthogonal(left: float, right: float, bottom: float, top: float, z_near: float, z_far: float) → Projection`

[projection.cpp, строка 135](../source/core/0cb84c1b45f2b1.html#f12)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует положения с использованием ортогональной проекции с заданными плоскостями отсечения.

<a id="entry-9e0c9e0beed5fe"></a>

### `create_orthogonal_aspect(size: float, aspect: float, z_near: float, z_far: float, flip_fov: bool = false) → Projection`

[projection.cpp, строка 141](../source/core/0cb84c1b45f2b1.html#f13)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует позиции с использованием ортогональной проекции с заданным размером, соотношением сторон X:Y и плоскостями отсечения.
`flip_fov` определяет, перевернуто ли поле зрения проекции по диагонали.

<a id="entry-583c58214fa18a"></a>

### `create_perspective(fovy: float, aspect: float, z_near: float, z_far: float, flip_fov: bool = false) → Projection`

[projection.cpp, строка 117](../source/core/0cb84c1b45f2b1.html#f9)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует позиции с использованием перспективной проекции с заданным полем зрения оси Y (в градусах), соотношением сторон X:Y и плоскостями отсечения.
`flip_fov` определяет, перевернуто ли поле зрения проекции по диагонали.

<a id="entry-087e22e6b5bb8a"></a>

### `create_perspective_hmd(fovy: float, aspect: float, z_near: float, z_far: float, flip_fov: bool, eye: int, intraocular_dist: float, convergence_dist: float) → Projection`

[projection.cpp, строка 123](../source/core/0cb84c1b45f2b1.html#f10)

Модификаторы `static`

Создает новую [Projection](type-Projection.md), которая проецирует положения с использованием перспективной проекции с заданным полем зрения оси Y (в градусах), соотношением сторон X:Y и расстояниями отсечения. Проекция настраивается для головного дисплея с заданным расстоянием между глазами и расстоянием до точки, на которой можно сфокусироваться.
`eye` создает проекцию для левого глаза, если установлено значение 1, или для правого глаза, если установлено значение 2.
`flip_fov` определяет, переворачивается ли поле зрения проекции по диагонали.

<a id="entry-570942ff305b4d"></a>

### `determinant() → float`

[projection.cpp, строка 40](../source/core/0cb84c1b45f2b1.html#f0)

Модификаторы `const`

Возвращает скалярное значение, которое является знаковым множителем, на который масштабируются площади этой матрицей. Если знак отрицательный, матрица меняет ориентацию площади.
Определитель можно использовать для вычисления обратимости матрицы или решения линейных систем уравнений, включающих матрицу, среди других приложений.

<a id="entry-1dcdad80e475cd"></a>

### `flipped_y() → Projection`

[projection.cpp, строка 240](../source/core/0cb84c1b45f2b1.html#f19)

Модификаторы `const`

Возвращает копию этой [Projection](type-Projection.md) с перевернутыми знаками значений столбца Y.

<a id="entry-25560ba1feb2eb"></a>

### `get_aspect() → float`

[projection.cpp, строка 858](../source/core/0cb84c1b45f2b1.html#f43)

Модификаторы `const`

Возвращает соотношение сторон X:Y области просмотра [Projection](type-Projection.md).

<a id="entry-49d8be32239e36"></a>

### `get_far_plane_half_extents() → Vector2`

[projection.cpp, строка 427](../source/core/0cb84c1b45f2b1.html#f31)

Модификаторы `const`

Возвращает размеры дальней плоскости отсечения проекции, деленные на два.

<a id="entry-197dcc57c4c67e"></a>

### `get_fov() → float`

[projection.cpp, строка 879](../source/core/0cb84c1b45f2b1.html#f46)

Модификаторы `const`

Возвращает горизонтальное поле зрения проекции (в градусах).

<a id="entry-ea73dab89961f7"></a>

### `get_fovy(fovx: float, aspect: float) → float`

[projection.h, строка 103](../source/core/d1e20cc358d358.html#f2)

Модификаторы `static`

Возвращает вертикальное поле зрения проекции (в градусах), связанное с заданным горизонтальным полем зрения (в градусах) и соотношением сторон.
**Примечание:** В отличие от большинства методов [Projection](type-Projection.md), `aspect` ожидается равным 1, деленной на соотношение сторон X:Y.

<a id="entry-9b8f680a194bd4"></a>

### `get_lod_multiplier() → float`

[projection.cpp, строка 893](../source/core/0cb84c1b45f2b1.html#f47)

Модификаторы `const`

Возвращает коэффициент, на который масштабируется видимый уровень детализации этой [Projection](type-Projection.md).

<a id="entry-ba833de0cd3c54"></a>

### `get_pixels_per_meter(for_pixel_width: int) → int`

[projection.cpp, строка 865](../source/core/0cb84c1b45f2b1.html#f44)

Модификаторы `const`

Возвращает `for_pixel_width`, деленный на ширину области просмотра, измеренную в метрах на ближней плоскости, после применения этой [Projection](type-Projection.md).

<a id="entry-1d5518fbe5ad27"></a>

### `get_projection_plane(plane: int) → Plane`

[projection.cpp, строка 171](../source/core/0cb84c1b45f2b1.html#f18)

Модификаторы `const`

Возвращает плоскость отсечения этой [Projection](type-Projection.md), индекс которой задан `plane`.
`plane` должен быть равен одному из `PLANE_NEAR`, `PLANE_FAR`, `PLANE_LEFT`, `PLANE_TOP`, `PLANE_RIGHT` или `PLANE_BOTTOM`.

<a id="entry-d46abeb6201edc"></a>

### `get_viewport_half_extents() → Vector2`

[projection.cpp, строка 418](../source/core/0cb84c1b45f2b1.html#f30)

Модификаторы `const`

Возвращает размеры плоскости области просмотра, на которую проецируются позиции этой [Projection](type-Projection.md), деленные на два.

<a id="entry-4a064ba18e4913"></a>

### `get_z_far() → float`

[projection.cpp, строка 404](../source/core/0cb84c1b45f2b1.html#f28)

Модификаторы `const`

Возвращает расстояние для данной [Projection](type-Projection.md), за пределами которого позиции обрезаются.

<a id="entry-b6ca6561e56d2a"></a>

### `get_z_near() → float`

[projection.cpp, строка 411](../source/core/0cb84c1b45f2b1.html#f29)

Модификаторы `const`

Возвращает расстояние для данной [Projection](type-Projection.md), перед которым позиции обрезаются.

<a id="entry-da0057925ab738"></a>

### `inverse() → Projection`

[projection.cpp, строка 545](../source/core/0cb84c1b45f2b1.html#f34)

Модификаторы `const`

Возвращает [Projection](type-Projection.md), которая выполняет обратное проективное преобразование данной [Projection](type-Projection.md).

<a id="entry-5e51d2692af4a3"></a>

### `is_orthogonal() → bool`

[projection.cpp, строка 873](../source/core/0cb84c1b45f2b1.html#f45)

Модификаторы `const`

Возвращает `true`, если эта [Projection](type-Projection.md) выполняет ортогональную проекцию.

<a id="entry-d3b4852daf874b"></a>

### `jitter_offseted(offset: Vector2) → Projection`

[projection.cpp, строка 246](../source/core/0cb84c1b45f2b1.html#f20)

Модификаторы `const`

Возвращает [Projection](type-Projection.md) со значениями X и Y из заданного [Vector2](type-Vector2.md), добавленными к первому и второму значениям конечного столбца соответственно.

<a id="entry-8854d4e05237ae"></a>

### `perspective_znear_adjusted(new_znear: float) → Projection`

[projection.cpp, строка 165](../source/core/0cb84c1b45f2b1.html#f17)

Модификаторы `const`

Возвращает [Projection](type-Projection.md) с ближним расстоянием отсечения, настроенным на `new_znear`.
**Примечание:** Исходная [Projection](type-Projection.md) должна быть перспективной проекцией.

## Конструкторы

<a id="entry-886cff17127ccf"></a>

### `Projection() → Projection`

[projection.cpp, строка 960](../source/core/0cb84c1b45f2b1.html#f52) · [projection.h, строка 160](../source/core/d1e20cc358d358.html#f8) · [projection.h, строка 162](../source/core/d1e20cc358d358.html#f9) · [Projection.cs, строка 840](../source/modules/71a0b2c05196fa.html#f26) · [Projection.cs, строка 867](../source/modules/71a0b2c05196fa.html#f27) · [Projection.cs, строка 879](../source/modules/71a0b2c05196fa.html#f28)

Создает инициализированную по умолчанию [Projection](type-Projection.md), идентичную `IDENTITY`.
**Примечание:** В C# это создает [Projection](type-Projection.md), идентичную `ZERO`.

<a id="entry-0a1bd0b61a0cde"></a>

### `Projection(from: Projection) → Projection`

[projection.cpp, строка 960](../source/core/0cb84c1b45f2b1.html#f52) · [projection.h, строка 160](../source/core/d1e20cc358d358.html#f8) · [projection.h, строка 162](../source/core/d1e20cc358d358.html#f9) · [Projection.cs, строка 840](../source/modules/71a0b2c05196fa.html#f26) · [Projection.cs, строка 867](../source/modules/71a0b2c05196fa.html#f27) · [Projection.cs, строка 879](../source/modules/71a0b2c05196fa.html#f28)

Создает [Projection](type-Projection.md) как копию заданной [Projection](type-Projection.md).

<a id="entry-7e10246822c52c"></a>

### `Projection(from: Transform3D) → Projection`

[projection.cpp, строка 960](../source/core/0cb84c1b45f2b1.html#f52) · [projection.h, строка 160](../source/core/d1e20cc358d358.html#f8) · [projection.h, строка 162](../source/core/d1e20cc358d358.html#f9) · [Projection.cs, строка 840](../source/modules/71a0b2c05196fa.html#f26) · [Projection.cs, строка 867](../source/modules/71a0b2c05196fa.html#f27) · [Projection.cs, строка 879](../source/modules/71a0b2c05196fa.html#f28)

Создает проекцию как копию заданного [Transform3D](type-Transform3D.md).

<a id="entry-96d0c33884421e"></a>

### `Projection(x_axis: Vector4, y_axis: Vector4, z_axis: Vector4, w_axis: Vector4) → Projection`

[projection.cpp, строка 960](../source/core/0cb84c1b45f2b1.html#f52) · [projection.h, строка 160](../source/core/d1e20cc358d358.html#f8) · [projection.h, строка 162](../source/core/d1e20cc358d358.html#f9) · [Projection.cs, строка 840](../source/modules/71a0b2c05196fa.html#f26) · [Projection.cs, строка 867](../source/modules/71a0b2c05196fa.html#f27) · [Projection.cs, строка 879](../source/modules/71a0b2c05196fa.html#f28)

Создает проекцию из четырех значений [Vector4](type-Vector4.md) (столбцов матрицы).

## Операторы

<a id="entry-641c8ba18ef416"></a>

### `operator !=(right: Projection) → bool`

Возвращает `true`, если проекции не равны.
**Примечание:** Из-за ошибок точности с плавающей точкой это может вернуть `true`, даже если проекции фактически равны. Метод `is_equal_approx` может быть добавлен в будущей версии Godot.

<a id="entry-7faa9e354fc6c1"></a>

### `operator *(right: Projection) → Projection`

Возвращает [Projection](type-Projection.md), которая применяет комбинированные преобразования этой [Projection](type-Projection.md) и `right`.

<a id="entry-a469a69f745392"></a>

### `operator *(right: Vector4) → Vector4`

Проецирует (умножает) заданный [Vector4](type-Vector4.md) на данную матрицу [Projection](type-Projection.md).

<a id="entry-774ea84196217d"></a>

### `operator ==(right: Projection) → bool`

Возвращает `true`, если проекции равны.
**Примечание:** Из-за ошибок точности с плавающей точкой это может вернуть `false`, даже если проекции фактически равны. Метод `is_equal_approx` может быть добавлен в будущей версии Godot.

<a id="entry-53e5c9f624214d"></a>

### `operator [](index: int) → Vector4`

Возвращает столбец [Projection](type-Projection.md) с заданным индексом.
Индексы имеют следующий порядок: x, y, z, w.

## Свойства

<a id="entry-e9b276924cc737"></a>

### `w`

Тип `Vector4` · По умолчанию `Vector4(0, 0, 0, 1)`

Вектор W матрицы проекции (столбец 3). Эквивалентно индексу массива `3`.

<a id="entry-4b591b7e0d87c2"></a>

### `x`

Тип `Vector4` · По умолчанию `Vector4(1, 0, 0, 0)`

Вектор X матрицы проекции (столбец 0). Эквивалентно индексу массива `0`.

<a id="entry-83814e80aea034"></a>

### `y`

Тип `Vector4` · По умолчанию `Vector4(0, 1, 0, 0)`

Вектор Y матрицы проекции (столбец 1). Эквивалентно индексу массива `1`.

<a id="entry-6b59cbd3bf72d9"></a>

### `z`

Тип `Vector4` · По умолчанию `Vector4(0, 0, 1, 0)`

Вектор Z матрицы проекции (столбец 2). Эквивалентно индексу массива `2`.

## Константы и перечисления

<a id="entry-efbdd983943ca0"></a>

### `PLANE_NEAR`

Значение `0` · Перечисление `Planes`

Значение индекса ближней плоскости отсечения проекции.

<a id="entry-ce97b87515ad37"></a>

### `PLANE_FAR`

Значение `1` · Перечисление `Planes`

Значение индекса дальней плоскости отсечения проекции.

<a id="entry-58a05b45d2ddef"></a>

### `PLANE_LEFT`

Значение `2` · Перечисление `Planes`

Значение индекса левой плоскости отсечения проекции.

<a id="entry-d7fb623d3bc969"></a>

### `PLANE_TOP`

Значение `3` · Перечисление `Planes`

Значение индекса левой плоскости отсечения проекции.

<a id="entry-541a7b12dd1abf"></a>

### `PLANE_RIGHT`

Значение `4` · Перечисление `Planes`

Значение индекса правой плоскости отсечения проекции.

<a id="entry-c57f418cc15a5a"></a>

### `PLANE_BOTTOM`

Значение `5` · Перечисление `Planes`

Значение индекса нижней плоскости отсечения проекции.

<a id="entry-867ad049211954"></a>

### `IDENTITY`

Значение `Projection(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)`

[Projection](type-Projection.md) без определенного преобразования. При применении к другим структурам данных преобразование не выполняется.

<a id="entry-8f4882e88ea3e5"></a>

### `ZERO`

Значение `Projection(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)`

[Projection](type-Projection.md) со всеми значениями, инициализированными до 0. При применении к другим структурам данных они будут обнулены.

## Реализация в исходниках

- [core/math/projection.cpp](../source/core/0cb84c1b45f2b1.html)
- [core/math/projection.h](../source/core/d1e20cc358d358.html)

## Операции бинарного интерфейса Variant

Тип значения при индексировании · `Vector4`

Отдельный деструктор · нет. Доступ по ключу · нет.

- `Projection == Variant → bool`
- `Projection != Variant → bool`
- `Projection not  → bool`
- `Projection * Vector4 → Vector4`
- `Projection == Projection → bool`
- `Projection != Projection → bool`
- `Projection * Projection → Projection`
- `Projection in Dictionary → bool`
- `Projection in Array → bool`
- Конструктор ABI №0 · `Projection()`
- Конструктор ABI №1 · `Projection(from: Projection)`
- Конструктор ABI №2 · `Projection(from: Transform3D)`
- Конструктор ABI №3 · `Projection(x_axis: Vector4, y_axis: Vector4, z_axis: Vector4, w_axis: Vector4)`
