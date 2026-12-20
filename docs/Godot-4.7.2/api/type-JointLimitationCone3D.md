# JointLimitationCone3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [JointLimitation3D](type-JointLimitation3D.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/JointLimitationCone3D.xml)

Ограничение формы конуса, взаимодействующее с [ChainIK3D](type-ChainIK3D.md).

Ограничение формы конуса, взаимодействующее с [ChainIK3D](type-ChainIK3D.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-2e4056e93776af"></a>

### `angle`

Тип `float` · Запись `set_angle` · Чтение `get_angle` · По умолчанию `1.5707964`

Диапазон радиуса отверстия, образованного конусом.
`0` градусов — сфера без отверстия, `180` градусов — полусфера, а `360` градусов — пустое пространство (без ограничений).

## Дополнительные методы в дампе Windows

<a id="entry-43ab78831bde17"></a>

### `set_angle(angle: float) → void`

[joint_limitation_cone_3d.cpp, строка 47](../source/scene/cd9a16fb9bea12.html#f1)

Записывает значение свойства `angle`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30de278ac0b765"></a>

### `get_angle() → float`

[joint_limitation_cone_3d.cpp, строка 52](../source/scene/cd9a16fb9bea12.html#f2)

Возвращает значение свойства `angle`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/3d/joint_limitation_cone_3d.cpp](../source/scene/cd9a16fb9bea12.html)
