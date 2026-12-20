# GLTFPhysicsBody

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/gltf/doc_classes/GLTFPhysicsBody.xml)

Представляет собой физическое тело glTF.

Представляет физическое тело как посредник между данными glTF `OMI_physics_body` и узлами Годо, и оно абстрагировано таким образом, что позволяет добавлять поддержку различных расширений физики glTF в будущем.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Runtime file loading and saving](../manual/tutorials/io/runtime_file_loading_and_saving.html)
- [OMI_physics_body glTF extension](https://github.com/omigroup/gltf-extensions/tree/main/extensions/2.0/OMI_physics_body)

## Методы

<a id="entry-2948b71c1862df"></a>

### `from_dictionary(dictionary: Dictionary) → GLTFPhysicsBody`

[gltf_physics_body.cpp, строка 254](../source/modules/a3be5b80a89c3a.html#f21)

Модификаторы `static`

Создает новый экземпляр GLTFPhysicsBody путем анализа указанного [Dictionary](type-Dictionary.md) в формате расширения `OMI_physics_body` glTF.

<a id="entry-484e40f6ff3ae8"></a>

### `from_node(body_node: CollisionObject3D) → GLTFPhysicsBody`

[gltf_physics_body.cpp, строка 182](../source/modules/a3be5b80a89c3a.html#f19)

Модификаторы `static`

Создает новый экземпляр GLTFPhysicsBody из заданного узла Godot [CollisionObject3D](type-CollisionObject3D.md).

<a id="entry-30c1e57bae9857"></a>

### `to_dictionary() → Dictionary`

[gltf_physics_body.cpp, строка 339](../source/modules/a3be5b80a89c3a.html#f22)

Модификаторы `const`

Сериализует этот экземпляр GLTFPhysicsBody в [Dictionary](type-Dictionary.md). Он будет в формате, ожидаемом расширением `OMI_physics_body` glTF.

<a id="entry-1d07fe39a78984"></a>

### `to_node() → CollisionObject3D`

[gltf_physics_body.cpp, строка 210](../source/modules/a3be5b80a89c3a.html#f20)

Модификаторы `const`

Преобразует этот экземпляр GLTFPhysicsBody в узел Godot [CollisionObject3D](type-CollisionObject3D.md).

## Свойства

<a id="entry-a58fb83ed86ab1"></a>

### `angular_velocity`

Тип `Vector3` · Запись `set_angular_velocity` · Чтение `get_angular_velocity` · По умолчанию `Vector3(0, 0, 0)`

Угловая скорость физического тела в радианах в секунду. Используется только в случае, если тип тела — «rigid» или «vehicle».

<a id="entry-db1c7c0653dad5"></a>

### `body_type`

Тип `String` · Запись `set_body_type` · Чтение `get_body_type` · По умолчанию `"rigid"`

Тип тела.
При импорте это управляет тем, какой тип узла [CollisionObject3D](type-CollisionObject3D.md) Godot должен генерировать. Допустимые значения: `"static"`, `"animatable"`, `"character"`, `"rigid"`, `"vehicle"` и `"trigger"`.
При экспорте это будет сжато до одного из типов движения `"static"`, `"kinematic"` или `"dynamic"` или свойства `"trigger"`.

<a id="entry-c769905e55531a"></a>

### `center_of_mass`

Тип `Vector3` · Запись `set_center_of_mass` · Чтение `get_center_of_mass` · По умолчанию `Vector3(0, 0, 0)`

Центр масс тела в метрах. Это в локальном пространстве относительно тела. По умолчанию центр масс — это начало координат тела.

<a id="entry-bc0f3946bd6878"></a>

### `inertia_diagonal`

Тип `Vector3` · Запись `set_inertia_diagonal` · Чтение `get_inertia_diagonal` · По умолчанию `Vector3(0, 0, 0)`

Сила инерции физического тела в килограммах на метр в квадрате (кг⋅м²). Это представляет инерцию вокруг главных осей, диагональ матрицы тензора инерции. Используется только в том случае, если тип тела «rigid» или «vehicle».
При преобразовании в узел Godot [RigidBody3D](type-RigidBody3D.md), если это значение равно нулю, инерция будет рассчитана автоматически.

<a id="entry-d502d9f0808e8a"></a>

### `inertia_orientation`

Тип `Quaternion` · Запись `set_inertia_orientation` · Чтение `get_inertia_orientation` · По умолчанию `Quaternion(0, 0, 0, 1)`

Ориентация инерции физического тела. Определяет вращение главных осей инерции относительно локальных осей объекта. Используется только в том случае, если тип тела — «rigid» или «vehicle», а `inertia_diagonal` имеет ненулевое значение.

<a id="entry-087ef42e781742"></a>

### `inertia_tensor`

Тип `Basis` · Запись `set_inertia_tensor` · Чтение `get_inertia_tensor` · По умолчанию `Basis(0, 0, 0, 0, 0, 0, 0, 0, 0)`

Тензор инерции физического тела в килограммах на метр в квадрате (кг⋅м²). Используется только в том случае, если тип тела — «rigid» или «vehicle».
При преобразовании в узел Godot [RigidBody3D](type-RigidBody3D.md), если это значение равно нулю, инерция будет рассчитана автоматически.

**deprecated** 

<a id="entry-1d4e7a1ad895af"></a>

### `linear_velocity`

Тип `Vector3` · Запись `set_linear_velocity` · Чтение `get_linear_velocity` · По умолчанию `Vector3(0, 0, 0)`

Линейная скорость физического тела в метрах в секунду. Используется только в случае, если тип тела — «rigid» или «vehicle».

<a id="entry-6d5014b2825a5f"></a>

### `mass`

Тип `float` · Запись `set_mass` · Чтение `get_mass` · По умолчанию `1.0`

Масса физического тела в килограммах. Используется только в случае, если тип тела — «rigid» или «vehicle».

## Дополнительные методы в дампе Windows

<a id="entry-91d1c287ca676a"></a>

### `get_body_type() → String`

[gltf_physics_body.cpp, строка 78](../source/modules/a3be5b80a89c3a.html#f1)

Возвращает значение свойства `body_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b488a7349f4a6"></a>

### `set_body_type(body_type: String) → void`

[gltf_physics_body.cpp, строка 98](../source/modules/a3be5b80a89c3a.html#f2)

Записывает значение свойства `body_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a096c8bea9190e"></a>

### `get_mass() → float`

[gltf_physics_body.cpp, строка 124](../source/modules/a3be5b80a89c3a.html#f5)

Возвращает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2f6fbe9b01b138"></a>

### `set_mass(mass: float) → void`

[gltf_physics_body.cpp, строка 128](../source/modules/a3be5b80a89c3a.html#f6)

Записывает значение свойства `mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6476b0b18ccc2b"></a>

### `get_linear_velocity() → Vector3`

[gltf_physics_body.cpp, строка 132](../source/modules/a3be5b80a89c3a.html#f7)

Возвращает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-61c6ae9efd32f4"></a>

### `set_linear_velocity(linear_velocity: Vector3) → void`

[gltf_physics_body.cpp, строка 136](../source/modules/a3be5b80a89c3a.html#f8)

Записывает значение свойства `linear_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-47475ac1f3a650"></a>

### `get_angular_velocity() → Vector3`

[gltf_physics_body.cpp, строка 140](../source/modules/a3be5b80a89c3a.html#f9)

Возвращает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-eae83e3a6a11dc"></a>

### `set_angular_velocity(angular_velocity: Vector3) → void`

[gltf_physics_body.cpp, строка 144](../source/modules/a3be5b80a89c3a.html#f10)

Записывает значение свойства `angular_velocity`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-31aa8805064254"></a>

### `get_center_of_mass() → Vector3`

[gltf_physics_body.cpp, строка 148](../source/modules/a3be5b80a89c3a.html#f11)

Возвращает значение свойства `center_of_mass`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-fca5da0276df8f"></a>

### `set_center_of_mass(center_of_mass: Vector3) → void`

[gltf_physics_body.cpp, строка 152](../source/modules/a3be5b80a89c3a.html#f12)

Записывает значение свойства `center_of_mass`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9e6c395c695462"></a>

### `get_inertia_diagonal() → Vector3`

[gltf_physics_body.cpp, строка 156](../source/modules/a3be5b80a89c3a.html#f13)

Возвращает значение свойства `inertia_diagonal`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-784139f2906baa"></a>

### `set_inertia_diagonal(inertia_diagonal: Vector3) → void`

[gltf_physics_body.cpp, строка 160](../source/modules/a3be5b80a89c3a.html#f14)

Записывает значение свойства `inertia_diagonal`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-651447c091198d"></a>

### `get_inertia_orientation() → Quaternion`

[gltf_physics_body.cpp, строка 164](../source/modules/a3be5b80a89c3a.html#f15)

Возвращает значение свойства `inertia_orientation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-726309b8f23015"></a>

### `set_inertia_orientation(inertia_orientation: Quaternion) → void`

[gltf_physics_body.cpp, строка 168](../source/modules/a3be5b80a89c3a.html#f16)

Записывает значение свойства `inertia_orientation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0fe9ef45494902"></a>

### `get_inertia_tensor() → Basis`

[gltf_physics_body.cpp, строка 173](../source/modules/a3be5b80a89c3a.html#f17)

Возвращает значение свойства `inertia_tensor`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-10d6704990b570"></a>

### `set_inertia_tensor(inertia_tensor: Basis) → void`

[gltf_physics_body.cpp, строка 177](../source/modules/a3be5b80a89c3a.html#f18)

Записывает значение свойства `inertia_tensor`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [modules/gltf/extensions/physics/gltf_physics_body.cpp](../source/modules/a3be5b80a89c3a.html)
