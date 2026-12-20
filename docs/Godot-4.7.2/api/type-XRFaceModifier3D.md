# XRFaceModifier3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRFaceModifier3D.xml)

Узел для управления стандартными сетками граней на основе весов [XRFaceTracker](type-XRFaceTracker.md).

Этот узел применяет массы из [XRFaceTracker](type-XRFaceTracker.md) к сетке с поддерживающими формами смешивания граней.
[Unified Expressions](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/unified-blendshapes) поддерживает формы смешивания, а также формы смешивания ARKit и SRanipal.
Узел пытается идентифицировать смешанные формы на основе сопоставления имён. Смешение форм должно соответствовать именам, указанным в таблице [Unified Expressions Compatibility](https://docs.vrcft.io/docs/tutorial-avatars/tutorial-avatars-extras/compatibility/overview).

**experimental** 

core · Создание экземпляра через ClassDB доступно

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Свойства

<a id="entry-1a6c904598bdbb"></a>

### `face_tracker`

Тип `StringName` · Запись `set_face_tracker` · Чтение `get_face_tracker` · По умолчанию `&"/user/face_tracker"`

Путь [XRFaceTracker](type-XRFaceTracker.md).

<a id="entry-e1625b828e93e3"></a>

### `target`

Тип `NodePath` · Запись `set_target` · Чтение `get_target` · По умолчанию `NodePath("")`

[NodePath](type-NodePath.md) грани [MeshInstance3D](type-MeshInstance3D.md).

## Дополнительные методы в дампе Windows

<a id="entry-7684cea56e6e48"></a>

### `set_face_tracker(tracker_name: StringName) → void`

[xr_face_modifier_3d.cpp, строка 506](../source/scene/a420ee042f7552.html#f4)

Записывает значение свойства `face_tracker`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-820cc0e54067b9"></a>

### `get_face_tracker() → StringName`

[xr_face_modifier_3d.cpp, строка 514](../source/scene/a420ee042f7552.html#f5)

Возвращает значение свойства `face_tracker`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-36f14b717a44fb"></a>

### `set_target(target: NodePath) → void`

[xr_face_modifier_3d.cpp, строка 518](../source/scene/a420ee042f7552.html#f6)

Записывает значение свойства `target`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-5e1d0af3915c28"></a>

### `get_target() → NodePath`

[xr_face_modifier_3d.cpp, строка 526](../source/scene/a420ee042f7552.html#f7)

Возвращает значение свойства `target`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/xr/xr_face_modifier_3d.cpp](../source/scene/a420ee042f7552.html)
