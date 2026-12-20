# BoneMap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/BoneMap.xml)

Описывает сопоставление названий костей для перенацеливания [Skeleton3D](type-Skeleton3D.md) на общие названия, определяемые [SkeletonProfile](type-SkeletonProfile.md).

Этот класс содержит словарь, который использует список имен костей в [SkeletonProfile](type-SkeletonProfile.md) в качестве имен ключей.
Назначая фактическое имя кости [Skeleton3D](type-Skeleton3D.md) в качестве значения ключа, он сопоставляет [Skeleton3D](type-Skeleton3D.md) с [SkeletonProfile](type-SkeletonProfile.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Retargeting 3D Skeletons](../manual/tutorials/assets_pipeline/retargeting_3d_skeletons.html)

## Методы

<a id="entry-8d60c84717d412"></a>

### `find_profile_bone_name(skeleton_bone_name: StringName) → StringName`

[bone_map.cpp, строка 99](../source/scene/cd16ddcfcaea0f.html#f8)

Модификаторы `const`

Возвращает имя кости профиля, имеющее `skeleton_bone_name`. Если не найдено, будет возвращено пустое [StringName](type-StringName.md).
В процессе перенацеливания возвращаемое имя кости — это имя кости целевого скелета.

<a id="entry-e99d135d126be6"></a>

### `get_skeleton_bone_name(profile_bone_name: StringName) → StringName`

[bone_map.cpp, строка 84](../source/scene/cd16ddcfcaea0f.html#f5)

Модификаторы `const`

Возвращает имя кости скелета, сопоставленное с `profile_bone_name`.
В процессе перенацеливания возвращаемое имя кости является именем кости исходного скелета.

<a id="entry-45d36dfb5e85e1"></a>

### `set_skeleton_bone_name(profile_bone_name: StringName, skeleton_bone_name: StringName) → void`

[bone_map.cpp, строка 94](../source/scene/cd16ddcfcaea0f.html#f7)

Сопоставляет имя кости скелета с `profile_bone_name`.
В процессе перенацеливания имя кости настройки — это имя кости исходного скелета.

## Свойства

<a id="entry-320c744c7f07a9"></a>

### `profile`

Тип `SkeletonProfile` · Запись `set_profile` · Чтение `get_profile`

[SkeletonProfile](type-SkeletonProfile.md) цели отображения. Ключевые имена в [BoneMap](type-BoneMap.md) синхронизированы с ним.

## Сигналы

<a id="entry-94c3be0ec580b7"></a>

### `bone_map_updated()`

Этот сигнал выдается при изменении значения ключа в [BoneMap](type-BoneMap.md). Он используется для проверки сопоставления и обновления редактора [BoneMap](type-BoneMap.md).

<a id="entry-d1bc16dbba4b51"></a>

### `profile_updated()`

Этот сигнал выдается при изменении значения в профиле или изменении ссылки на профиль. Он используется для обновления имен ключей в [BoneMap](type-BoneMap.md) и для перерисовки редактора [BoneMap](type-BoneMap.md).

## Дополнительные методы в дампе Windows

<a id="entry-a4c059c6ed4ce9"></a>

### `get_profile() → SkeletonProfile`

[bone_map.cpp, строка 65](../source/scene/cd16ddcfcaea0f.html#f3)

Возвращает значение свойства `profile`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2251ba8a39a675"></a>

### `set_profile(profile: SkeletonProfile) → void`

[bone_map.cpp, строка 69](../source/scene/cd16ddcfcaea0f.html#f4)

Записывает значение свойства `profile`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/bone_map.cpp](../source/scene/cd16ddcfcaea0f.html)
