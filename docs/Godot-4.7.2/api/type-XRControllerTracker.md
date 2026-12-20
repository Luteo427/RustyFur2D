# XRControllerTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRControllerTracker.xml)

Гусеничный контроллер.

Экземпляр этого объекта представляет отслеживаемый контроллер.
Поскольку контроллеры включены и [XRInterface](type-XRInterface.md) обнаруживает их, экземпляры этого объекта автоматически добавляются в этот список активных объектов отслеживания, доступных через [XRServer](type-XRServer.md).
[XRController3D](type-XRController3D.md) потребляет объекты этого типа и должен использоваться в вашем проекте.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Свойства

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_tracker_type` · Чтение `get_tracker_type` · Переопределяет `XRTracker` · Перечисление `XRServer.TrackerType` · По умолчанию `2`

Свойство унаследовано от [XRTracker](type-XRTracker.md). Здесь приведено значение для XRControllerTracker.

Тип трекера.

## Реализация в исходниках

- [servers/xr/xr_controller_tracker.h](../source/servers/db2abd7cf6308f.html)
