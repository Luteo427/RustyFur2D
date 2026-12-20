# XRTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRTracker.xml)

Отслеживаемый объект.

Этот объект является основой всех XR-трекеров.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Свойства

<a id="entry-03730027d50947"></a>

### `description`

Тип `String` · Запись `set_tracker_desc` · Чтение `get_tracker_desc` · По умолчанию `""`

Описание этого трекера.

<a id="entry-461a8982f77be0"></a>

### `name`

Тип `StringName` · Запись `set_tracker_name` · Чтение `get_tracker_name` · По умолчанию `&"Unknown"`

Уникальное имя этого трекера. Доступные трекеры различаются в разных средах выполнения XR и часто могут быть настроены пользователем. Godot поддерживает ряд зарезервированных имён, которые [XRInterface](type-XRInterface.md) должен реализовать, если это применимо:
- `"head"` идентифицирует [XRPositionalTracker](type-XRPositionalTracker.md) головы игрока
- `"left_hand"` идентифицирует [XRControllerTracker](type-XRControllerTracker.md) в левой руке игрока
- `"right_hand"` идентифицирует [XRControllerTracker](type-XRControllerTracker.md) в правой руке игрока
- `"/user/hand_tracker/left"` идентифицирует [XRHandTracker](type-XRHandTracker.md) для левой руки игрока
- `"/user/hand_tracker/right"` идентифицирует [XRHandTracker](type-XRHandTracker.md) для правой руки игрока
- `"/user/body_tracker"` идентифицирует [XRBodyTracker](type-XRBodyTracker.md) для тела игрока
- `"/user/face_tracker"` идентифицирует [XRFaceTracker](type-XRFaceTracker.md) для лица игрока

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_tracker_type` · Чтение `get_tracker_type` · Перечисление `XRServer.TrackerType` · По умолчанию `128`

Тип трекера.

## Дополнительные методы в дампе Windows

<a id="entry-483d52d9d134ce"></a>

### `get_tracker_type() → enum::XRServer.TrackerType`

[xr_tracker.cpp, строка 53](../source/servers/d903d379f1035e.html#f2)

Возвращает значение свойства `type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-aa3f52ef531a00"></a>

### `set_tracker_type(type: enum::XRServer.TrackerType) → void`

[xr_tracker.cpp, строка 49](../source/servers/d903d379f1035e.html#f1)

Записывает значение свойства `type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-95e6209a2440e4"></a>

### `get_tracker_name() → StringName`

[xr_tracker.cpp, строка 62](../source/servers/d903d379f1035e.html#f4)

Возвращает значение свойства `name`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b0a1a1eb64c635"></a>

### `set_tracker_name(name: StringName) → void`

[xr_tracker.cpp, строка 57](../source/servers/d903d379f1035e.html#f3)

Записывает значение свойства `name`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2b9279c27e3bec"></a>

### `get_tracker_desc() → String`

[xr_tracker.cpp, строка 70](../source/servers/d903d379f1035e.html#f6)

Возвращает значение свойства `description`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d0bc761caa4638"></a>

### `set_tracker_desc(description: String) → void`

[xr_tracker.cpp, строка 66](../source/servers/d903d379f1035e.html#f5)

Записывает значение свойства `description`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/xr/xr_tracker.cpp](../source/servers/d903d379f1035e.html)
