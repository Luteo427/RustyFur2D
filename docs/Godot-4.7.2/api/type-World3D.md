# World3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/World3D.xml)

Ресурс, содержащий все компоненты трехмерного мира, такие как визуальный сценарий и физическое пространство.

Класс, в котором есть все, что относится к миру: физическое пространство, визуальный сценарий и звуковое пространство. 3D-узлы регистрируют свои ресурсы в текущем 3D-мире.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Ray-casting](../manual/tutorials/physics/ray-casting.html)

## Свойства

<a id="entry-6334de21b8b230"></a>

### `camera_attributes`

Тип `CameraAttributes` · Запись `set_camera_attributes` · Чтение `get_camera_attributes`

Ресурс [CameraAttributes](type-CameraAttributes.md) по умолчанию, который следует использовать, если для [Camera3D](type-Camera3D.md) ничего не установлено.

<a id="entry-e5979f0977ed05"></a>

### `direct_space_state`

Тип `PhysicsDirectSpaceState3D` · Чтение `get_direct_space_state`

Прямой доступ к состоянию трехмерного пространства физики мира. Используется для запроса текущих и потенциальных столкновений. При использовании многопоточной физики доступ ограничен `Node._physics_process` в основном потоке.

<a id="entry-4457d974ce6a6f"></a>

### `environment`

Тип `Environment` · Запись `set_environment` · Чтение `get_environment`

[Environment](type-Environment.md) этого World3D.

<a id="entry-93c31f38aa587e"></a>

### `fallback_environment`

Тип `Environment` · Запись `set_fallback_environment` · Чтение `get_fallback_environment`

Резервная среда World3D будет использоваться в случае сбоя или отсутствия `environment`.

<a id="entry-cbac015e036ec1"></a>

### `navigation_map`

Тип `RID` · Чтение `get_navigation_map`

[RID](type-RID.md) навигационной карты этого мира. Используется [NavigationServer3D](type-NavigationServer3D.md).

<a id="entry-cbc3dd11d7eefd"></a>

### `scenario`

Тип `RID` · Чтение `get_scenario`

Визуальный сценарий World3D.

<a id="entry-9cc6c9fa5bbd2f"></a>

### `space`

Тип `RID` · Чтение `get_space`

Физическое пространство World3D.

## Дополнительные методы в дампе Windows

<a id="entry-f943b94405f2af"></a>

### `get_space() → RID`

[world_3d.cpp, строка 52](../source/scene/732e6254e440d5.html#f2)

Возвращает значение свойства `space`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-612799525c718b"></a>

### `get_navigation_map() → RID`

[world_3d.cpp, строка 67](../source/scene/732e6254e440d5.html#f3)

Возвращает значение свойства `navigation_map`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e14b1fdfd0d97a"></a>

### `get_scenario() → RID`

[world_3d.cpp, строка 83](../source/scene/732e6254e440d5.html#f4)

Возвращает значение свойства `scenario`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-9697ae157c57e9"></a>

### `set_environment(env: Environment) → void`

[world_3d.cpp, строка 87](../source/scene/732e6254e440d5.html#f5)

Записывает значение свойства `environment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bd7e4be3324444"></a>

### `get_environment() → Environment`

[world_3d.cpp, строка 102](../source/scene/732e6254e440d5.html#f6)

Возвращает значение свойства `environment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2e096c71fc2e13"></a>

### `set_fallback_environment(env: Environment) → void`

[world_3d.cpp, строка 106](../source/scene/732e6254e440d5.html#f7)

Записывает значение свойства `fallback_environment`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-312218aaedfbcd"></a>

### `get_fallback_environment() → Environment`

[world_3d.cpp, строка 121](../source/scene/732e6254e440d5.html#f8)

Возвращает значение свойства `fallback_environment`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-c3848f8eb88822"></a>

### `set_camera_attributes(attributes: CameraAttributes) → void`

[world_3d.cpp, строка 125](../source/scene/732e6254e440d5.html#f9)

Записывает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-afa2cdb1289023"></a>

### `get_camera_attributes() → CameraAttributes`

[world_3d.cpp, строка 134](../source/scene/732e6254e440d5.html#f10)

Возвращает значение свойства `camera_attributes`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-1b7557153075ea"></a>

### `get_direct_space_state() → PhysicsDirectSpaceState3D`

[world_3d.cpp, строка 152](../source/scene/732e6254e440d5.html#f13)

Возвращает значение свойства `direct_space_state`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [scene/resources/3d/world_3d.cpp](../source/scene/732e6254e440d5.html)
- [scene/resources/3d/world_3d.h](../source/scene/80e00b1953c735.html)
