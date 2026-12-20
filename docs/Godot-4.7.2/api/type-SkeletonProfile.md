# SkeletonProfile

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonProfile.xml)

Базовый класс для профиля виртуального скелета, используемого в качестве цели для перенацеливания.

Этот ресурс используется в [EditorScenePostImport](type-EditorScenePostImport.md). Некоторые параметры ссылаются на кости в [Skeleton3D](type-Skeleton3D.md), [Skin](type-Skin.md), [Animation](type-Animation.md), а некоторые другие узлы переписываются на основе параметров [SkeletonProfile](type-SkeletonProfile.md).
**Примечание:** Эти параметры необходимо устанавливать только при создании пользовательского профиля. В [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) они определены внутренне как значения, доступные только для чтения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Retargeting 3D Skeletons](../manual/tutorials/assets_pipeline/retargeting_3d_skeletons.html)

## Методы

<a id="entry-f3520f93831986"></a>

### `find_bone(bone_name: StringName) → int`

[skeleton_profile.cpp, строка 268](../source/scene/36fb4302d69282.html#f16)

Модификаторы `const`

Возвращает индекс кости, имя которого совпадает с `bone_name`.

<a id="entry-9dde1095a48a2a"></a>

### `get_bone_name(bone_idx: int) → StringName`

[skeleton_profile.cpp, строка 288](../source/scene/36fb4302d69282.html#f18)

Модификаторы `const`

Возвращает имя кости в `bone_idx`, которое будет ключевым именем в [BoneMap](type-BoneMap.md).
В процессе перенацеливания возвращаемое имя кости является именем кости целевого скелета.

<a id="entry-e78e72c7d6bdab"></a>

### `get_bone_parent(bone_idx: int) → StringName`

[skeleton_profile.cpp, строка 302](../source/scene/36fb4302d69282.html#f20)

Модификаторы `const`

Возвращает имя кости, которая является родителем кости в `bone_idx`. Результат пустой, если у кости нет родителя.

<a id="entry-46a564e04bc36b"></a>

### `get_bone_tail(bone_idx: int) → StringName`

[skeleton_profile.cpp, строка 331](../source/scene/36fb4302d69282.html#f24)

Модификаторы `const`

Возвращает имя кости, которая является хвостом кости по адресу `bone_idx`.

<a id="entry-74ef4e12c8381e"></a>

### `get_group(bone_idx: int) → StringName`

[skeleton_profile.cpp, строка 373](../source/scene/36fb4302d69282.html#f30)

Модификаторы `const`

Возвращает группу кости по параметру `bone_idx`.

<a id="entry-23b5b3845e79aa"></a>

### `get_group_name(group_idx: int) → StringName`

[skeleton_profile.cpp, строка 226](../source/scene/36fb4302d69282.html#f10)

Модификаторы `const`

Возвращает имя группы в `group_idx`, которая будет группой рисования в редакторе [BoneMap](type-BoneMap.md).

<a id="entry-e82791c08ef68e"></a>

### `get_handle_offset(bone_idx: int) → Vector2`

[skeleton_profile.cpp, строка 359](../source/scene/36fb4302d69282.html#f28)

Модификаторы `const`

Возвращает смещение кости в `bone_idx`, которое будет позицией кнопки в редакторе [BoneMap](type-BoneMap.md).
Это смещение с началом в левом верхнем углу квадрата.

<a id="entry-2f74b40c154e6e"></a>

### `get_reference_pose(bone_idx: int) → Transform3D`

[skeleton_profile.cpp, строка 345](../source/scene/36fb4302d69282.html#f26)

Модификаторы `const`

Возвращает преобразование опорной позы для кости `bone_idx`.

<a id="entry-4cd87cdde11469"></a>

### `get_tail_direction(bone_idx: int) → int`

[skeleton_profile.cpp, строка 316](../source/scene/36fb4302d69282.html#f22)

Модификаторы `const`

Перечисление результата `SkeletonProfile.TailDirection`

Возвращает направление хвоста кости в `bone_idx`.

<a id="entry-5134cd35a6143b"></a>

### `get_texture(group_idx: int) → Texture2D`

[skeleton_profile.cpp, строка 240](../source/scene/36fb4302d69282.html#f12)

Модификаторы `const`

Возвращает текстуру группы в `group_idx`, которая будет фоновым изображением группы рисования в редакторе [BoneMap](type-BoneMap.md).

<a id="entry-5696f8cbba25a7"></a>

### `is_required(bone_idx: int) → bool`

[skeleton_profile.cpp, строка 387](../source/scene/36fb4302d69282.html#f32)

Модификаторы `const`

Возвращает, требуется ли кость в `bone_idx` для перенацеливания.
Это значение используется редактором карты костей. Если этот метод возвращает `true` и кость не назначена, цвет ручки будет красным в редакторе карты костей.

<a id="entry-7c40dfec090a9f"></a>

### `set_bone_name(bone_idx: int, bone_name: StringName) → void`

[skeleton_profile.cpp, строка 293](../source/scene/36fb4302d69282.html#f19)

Устанавливает имя кости в `bone_idx`, которое будет ключевым именем в [BoneMap](type-BoneMap.md).
В процессе перенацеливания имя кости настройки — это имя кости целевого скелета.

<a id="entry-03257d195a589b"></a>

### `set_bone_parent(bone_idx: int, bone_parent: StringName) → void`

[skeleton_profile.cpp, строка 307](../source/scene/36fb4302d69282.html#f21)

Устанавливает кость с именем `bone_parent` как родительскую для кости с `bone_idx`. Если передана пустая строка, то у кости нет родителя.

<a id="entry-066f302670354c"></a>

### `set_bone_tail(bone_idx: int, bone_tail: StringName) → void`

[skeleton_profile.cpp, строка 336](../source/scene/36fb4302d69282.html#f25)

Устанавливает кость с именем `bone_tail` в качестве хвоста кости с координатами `bone_idx`.

<a id="entry-833a321a665f03"></a>

### `set_group(bone_idx: int, group: StringName) → void`

[skeleton_profile.cpp, строка 378](../source/scene/36fb4302d69282.html#f31)

Устанавливает группу кости в `bone_idx`.

<a id="entry-2a50f5de233f74"></a>

### `set_group_name(group_idx: int, group_name: StringName) → void`

[skeleton_profile.cpp, строка 231](../source/scene/36fb4302d69282.html#f11)

Задает имя группы в `group_idx`, которая будет группой рисования в редакторе [BoneMap](type-BoneMap.md).

<a id="entry-27bf9cfe0ded3e"></a>

### `set_handle_offset(bone_idx: int, handle_offset: Vector2) → void`

[skeleton_profile.cpp, строка 364](../source/scene/36fb4302d69282.html#f29)

Устанавливает смещение кости в `bone_idx`, которое будет позицией кнопки в редакторе [BoneMap](type-BoneMap.md).
Это смещение с началом в левом верхнем углу квадрата.

<a id="entry-c3fbcae74a162f"></a>

### `set_reference_pose(bone_idx: int, bone_name: Transform3D) → void`

[skeleton_profile.cpp, строка 350](../source/scene/36fb4302d69282.html#f27)

Устанавливает преобразование опорной позы для кости `bone_idx`.

<a id="entry-614fbfcd4ba0f5"></a>

### `set_required(bone_idx: int, required: bool) → void`

[skeleton_profile.cpp, строка 392](../source/scene/36fb4302d69282.html#f33)

Устанавливает требуемый статус для кости `bone_idx` на `required`.

<a id="entry-f33322ade1924d"></a>

### `set_tail_direction(bone_idx: int, tail_direction: int) → void`

[skeleton_profile.cpp, строка 321](../source/scene/36fb4302d69282.html#f23)

Аргумент `tail_direction` · Перечисление `SkeletonProfile.TailDirection`

Устанавливает направление хвоста кости в `bone_idx`.
**Примечание:** Это только указывает метод расчета. Фактические требуемые координаты должны храниться во внешнем скелете, поэтому сам расчет должен выполняться извне.

<a id="entry-c56cd7756a40ee"></a>

### `set_texture(group_idx: int, texture: Texture2D) → void`

[skeleton_profile.cpp, строка 245](../source/scene/36fb4302d69282.html#f13)

Устанавливает текстуру группы в `group_idx`, которая будет фоновым изображением группы рисования в редакторе [BoneMap](type-BoneMap.md).

## Свойства

<a id="entry-9ea6380bc31dd6"></a>

### `bone_size`

Тип `int` · Запись `set_bone_size` · Чтение `get_bone_size` · По умолчанию `0`

Количество костей в редакторе [BoneMap](type-BoneMap.md) раздела перенацеливания. Например, [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) имеет 56 костей.
Размер элементов в [BoneMap](type-BoneMap.md) обновляется при изменении этого свойства в назначенном ему [SkeletonProfile](type-SkeletonProfile.md).

<a id="entry-1cabbcea186b8a"></a>

### `group_size`

Тип `int` · Запись `set_group_size` · Чтение `get_group_size` · По умолчанию `0`

Количество групп костей в редакторе [BoneMap](type-BoneMap.md) раздела перенацеливания. Например, [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) имеет 4 группы.
Это свойство существует для разделения списка костей на несколько разделов в редакторе.

<a id="entry-6fe4cb07080f0b"></a>

### `root_bone`

Тип `StringName` · Запись `set_root_bone` · Чтение `get_root_bone` · По умолчанию `&""`

Имя кости, которая будет использоваться как корневая кость в [AnimationTree](type-AnimationTree.md). Это должна быть кость родителя бедер, которая существует в начале координат мира.

<a id="entry-7870cac1f0f95e"></a>

### `scale_base_bone`

Тип `StringName` · Запись `set_scale_base_bone` · Чтение `get_scale_base_bone` · По умолчанию `&""`

Имя кости, которое будет использовать высоту модели как коэффициент для нормализации. Например, [SkeletonProfileHumanoid](type-SkeletonProfileHumanoid.md) определяет ее как `Hips`.

## Сигналы

<a id="entry-d1bc16dbba4b51"></a>

### `profile_updated()`

Этот сигнал выдается при изменении значения в профиле. Он используется для обновления имени ключа в [BoneMap](type-BoneMap.md) и перерисовки редактора [BoneMap](type-BoneMap.md).
**Примечание:** Этот сигнал не подключен напрямую к редактору для упрощения ссылки, вместо этого он передается редактору через [BoneMap](type-BoneMap.md).

## Константы и перечисления

<a id="entry-e8d14ba65ea08f"></a>

### `TAIL_DIRECTION_AVERAGE_CHILDREN`

Значение `0` · Перечисление `TailDirection`

Направление к средним координатам костных детей.

<a id="entry-9a613628ccb0eb"></a>

### `TAIL_DIRECTION_SPECIFIC_CHILD`

Значение `1` · Перечисление `TailDirection`

Направление к координатам указанного ребенка кости.

<a id="entry-5d84dcb12aae5d"></a>

### `TAIL_DIRECTION_END`

Значение `2` · Перечисление `TailDirection`

Направление не рассчитано.

## Дополнительные методы в дампе Windows

<a id="entry-82018ef3bb3f27"></a>

### `set_root_bone(bone_name: StringName) → void`

[skeleton_profile.cpp, строка 194](../source/scene/36fb4302d69282.html#f5)

Записывает значение свойства `root_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1c4d3b4d94e1d5"></a>

### `get_root_bone() → StringName`

[skeleton_profile.cpp, строка 190](../source/scene/36fb4302d69282.html#f4)

Возвращает значение свойства `root_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-783ded57fe509c"></a>

### `set_scale_base_bone(bone_name: StringName) → void`

[skeleton_profile.cpp, строка 205](../source/scene/36fb4302d69282.html#f7)

Записывает значение свойства `scale_base_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2df20797c40eb0"></a>

### `get_scale_base_bone() → StringName`

[skeleton_profile.cpp, строка 201](../source/scene/36fb4302d69282.html#f6)

Возвращает значение свойства `scale_base_bone`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8a04271a9b04b8"></a>

### `set_group_size(size: int) → void`

[skeleton_profile.cpp, строка 216](../source/scene/36fb4302d69282.html#f9)

Записывает значение свойства `group_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-9492b040a4f9b3"></a>

### `get_group_size() → int`

[skeleton_profile.cpp, строка 212](../source/scene/36fb4302d69282.html#f8)

Возвращает значение свойства `group_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0b95651c5c380a"></a>

### `set_bone_size(size: int) → void`

[skeleton_profile.cpp, строка 258](../source/scene/36fb4302d69282.html#f15)

Записывает значение свойства `bone_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-a750f1bbc2cd20"></a>

### `get_bone_size() → int`

[skeleton_profile.cpp, строка 254](../source/scene/36fb4302d69282.html#f14)

Возвращает значение свойства `bone_size`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/skeleton_profile.cpp](../source/scene/36fb4302d69282.html)
