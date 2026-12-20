# XRBodyTracker

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [XRPositionalTracker](type-XRPositionalTracker.md) → [XRTracker](type-XRTracker.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/XRBodyTracker.xml)

Гусеничное тело в XR.

Система отслеживания тела создаст экземпляр этого объекта и добавит его в [XRServer](type-XRServer.md). Затем эта система отслеживания получит данные скелета, преобразует их в скелет гуманоида Godot и сохранит эти данные в объекте [XRBodyTracker](type-XRBodyTracker.md). 
Используйте [XRBodyModifier3D](type-XRBodyModifier3D.md) для анимации сетки тела с использованием данных отслеживания тела.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [XR documentation index](../manual/tutorials/xr/index.html)

## Методы

<a id="entry-84313c00081442"></a>

### `get_joint_flags(joint: int) → int`

[xr_body_tracker.cpp, строка 179](../source/servers/6cbeefd1e96229.html#f8)

Модификаторы `const`

Перечисление результата `XRBodyTracker.JointFlags`

Аргумент `joint` · Перечисление `XRBodyTracker.Joint`

Возвращает флаги о достоверности данных отслеживания для указанного сустава тела.

<a id="entry-718b62b3f608d6"></a>

### `get_joint_transform(joint: int) → Transform3D`

[xr_body_tracker.cpp, строка 189](../source/servers/6cbeefd1e96229.html#f10)

Модификаторы `const`

Аргумент `joint` · Перечисление `XRBodyTracker.Joint`

Возвращает преобразование для заданного сочленения тела.

<a id="entry-aaa1a0c31ebe89"></a>

### `set_joint_flags(joint: int, flags: int) → void`

[xr_body_tracker.cpp, строка 174](../source/servers/6cbeefd1e96229.html#f7)

Аргумент `joint` · Перечисление `XRBodyTracker.Joint`

Аргумент `flags` · Перечисление `XRBodyTracker.JointFlags` · Битовая маска `true`

Устанавливает флаги о достоверности данных отслеживания для данного сустава тела.

<a id="entry-2bc8cc66e8c315"></a>

### `set_joint_transform(joint: int, transform: Transform3D) → void`

[xr_body_tracker.cpp, строка 184](../source/servers/6cbeefd1e96229.html#f9)

Аргумент `joint` · Перечисление `XRBodyTracker.Joint`

Устанавливает преобразование для заданного сочленения тела.

## Свойства

<a id="entry-2e4417d0baf6c8"></a>

### `body_flags`

Тип `int` · Запись `set_body_flags` · Чтение `get_body_flags` · Перечисление `XRBodyTracker.BodyFlags` · Битовая маска `true` · По умолчанию `0`

Тип собираемых данных отслеживания тела.

<a id="entry-43a906fffe1322"></a>

### `has_tracking_data`

Тип `bool` · Запись `set_has_tracking_data` · Чтение `get_has_tracking_data` · По умолчанию `false`

Если `true`, данные отслеживания тела действительны.

<a id="entry-0167bf8ad0e734"></a>

### `type`

Тип `int` · Запись `set_tracker_type` · Чтение `get_tracker_type` · Переопределяет `XRTracker` · Перечисление `XRServer.TrackerType` · По умолчанию `32`

Свойство унаследовано от [XRTracker](type-XRTracker.md). Здесь приведено значение для XRBodyTracker.

Тип трекера.

## Константы и перечисления

<a id="entry-1cef91d03dcba2"></a>

### `BODY_FLAG_UPPER_BODY_SUPPORTED`

Значение `1` · Перечисление `BodyFlags` · Битовая маска `true`

Поддерживается отслеживание верхней части тела.

<a id="entry-be515eac70e260"></a>

### `BODY_FLAG_LOWER_BODY_SUPPORTED`

Значение `2` · Перечисление `BodyFlags` · Битовая маска `true`

Поддерживается отслеживание нижней части тела.

<a id="entry-8784acd2e35b26"></a>

### `BODY_FLAG_HANDS_SUPPORTED`

Значение `4` · Перечисление `BodyFlags` · Битовая маска `true`

Поддерживается отслеживание рук.

<a id="entry-0da4dec49c958d"></a>

### `JOINT_ROOT`

Значение `0` · Перечисление `Joint`

Корневой сустав.

<a id="entry-51128e04bf7d44"></a>

### `JOINT_HIPS`

Значение `1` · Перечисление `Joint`

Тазобедренный сустав.

<a id="entry-ea8ef5240d91ef"></a>

### `JOINT_SPINE`

Значение `2` · Перечисление `Joint`

Позвоночник.

<a id="entry-d6f9f22591dd24"></a>

### `JOINT_CHEST`

Значение `3` · Перечисление `Joint`

Грудной сустав.

<a id="entry-04b71a7f906905"></a>

### `JOINT_UPPER_CHEST`

Значение `4` · Перечисление `Joint`

Верхний грудной сустав.

<a id="entry-d6322a349f4569"></a>

### `JOINT_NECK`

Значение `5` · Перечисление `Joint`

Шейный сустав.

<a id="entry-345be25baa842e"></a>

### `JOINT_HEAD`

Значение `6` · Перечисление `Joint`

Головной сустав.

<a id="entry-ec200dd48fdaf1"></a>

### `JOINT_HEAD_TIP`

Значение `7` · Перечисление `Joint`

Сустав кончика головы.

<a id="entry-00f9ac6941d7a5"></a>

### `JOINT_LEFT_SHOULDER`

Значение `8` · Перечисление `Joint`

Левый плечевой сустав.

<a id="entry-c3b3fdf33de936"></a>

### `JOINT_LEFT_UPPER_ARM`

Значение `9` · Перечисление `Joint`

Левый верхний сустав руки.

<a id="entry-fd9eec3c1b3274"></a>

### `JOINT_LEFT_LOWER_ARM`

Значение `10` · Перечисление `Joint`

Левый нижний сустав руки.

<a id="entry-24c3aaa75c296d"></a>

### `JOINT_RIGHT_SHOULDER`

Значение `11` · Перечисление `Joint`

Правый плечевой сустав.

<a id="entry-583f8c715dce81"></a>

### `JOINT_RIGHT_UPPER_ARM`

Значение `12` · Перечисление `Joint`

Правый верхний сустав руки.

<a id="entry-c814fbc54601c1"></a>

### `JOINT_RIGHT_LOWER_ARM`

Значение `13` · Перечисление `Joint`

Правый нижний сустав руки.

<a id="entry-c5e4fd39d54142"></a>

### `JOINT_LEFT_UPPER_LEG`

Значение `14` · Перечисление `Joint`

Левый верхний сустав ноги.

<a id="entry-866817713b5d37"></a>

### `JOINT_LEFT_LOWER_LEG`

Значение `15` · Перечисление `Joint`

Сустав левой голени.

<a id="entry-3c076a3d55e493"></a>

### `JOINT_LEFT_FOOT`

Значение `16` · Перечисление `Joint`

Сустав левой стопы.

<a id="entry-51903127524543"></a>

### `JOINT_LEFT_TOES`

Значение `17` · Перечисление `Joint`

Сустав большого пальца левой ноги.

<a id="entry-30a4843049f606"></a>

### `JOINT_RIGHT_UPPER_LEG`

Значение `18` · Перечисление `Joint`

Правый верхний сустав ноги.

<a id="entry-b28e599d3d65a5"></a>

### `JOINT_RIGHT_LOWER_LEG`

Значение `19` · Перечисление `Joint`

Правый голеностопный сустав.

<a id="entry-1727e450b43829"></a>

### `JOINT_RIGHT_FOOT`

Значение `20` · Перечисление `Joint`

Сустав правой стопы.

<a id="entry-19f579534951d8"></a>

### `JOINT_RIGHT_TOES`

Значение `21` · Перечисление `Joint`

Сустав большого пальца правой ноги.

<a id="entry-c523a98878e7c7"></a>

### `JOINT_LEFT_HAND`

Значение `22` · Перечисление `Joint`

Сустав левой руки.

<a id="entry-0d76b3870236d8"></a>

### `JOINT_LEFT_PALM`

Значение `23` · Перечисление `Joint`

Левый ладонный сустав.

<a id="entry-11728098e5da10"></a>

### `JOINT_LEFT_WRIST`

Значение `24` · Перечисление `Joint`

Левый лучезапястный сустав.

<a id="entry-749b6614746382"></a>

### `JOINT_LEFT_THUMB_METACARPAL`

Значение `25` · Перечисление `Joint`

Пястно-запястный сустав большого пальца левой руки.

<a id="entry-e6ee0aa47f8b57"></a>

### `JOINT_LEFT_THUMB_PHALANX_PROXIMAL`

Значение `26` · Перечисление `Joint`

Проксимальный сустав фаланги большого пальца левой руки.

<a id="entry-39c984b35ab7b9"></a>

### `JOINT_LEFT_THUMB_PHALANX_DISTAL`

Значение `27` · Перечисление `Joint`

Дистальный сустав фаланги большого пальца левой руки.

<a id="entry-495991ebb44a06"></a>

### `JOINT_LEFT_THUMB_TIP`

Значение `28` · Перечисление `Joint`

Сустав большого пальца левой руки.

<a id="entry-568aba042623db"></a>

### `JOINT_LEFT_INDEX_FINGER_METACARPAL`

Значение `29` · Перечисление `Joint`

Пястно-запястный сустав указательного пальца левой руки.

<a id="entry-1f3fecd5e859dd"></a>

### `JOINT_LEFT_INDEX_FINGER_PHALANX_PROXIMAL`

Значение `30` · Перечисление `Joint`

Проксимальный сустав фаланги указательного пальца левой руки.

<a id="entry-af1840a4db87e7"></a>

### `JOINT_LEFT_INDEX_FINGER_PHALANX_INTERMEDIATE`

Значение `31` · Перечисление `Joint`

Промежуточный сустав фаланги указательного пальца левой руки.

<a id="entry-bbc8cc786b8fa1"></a>

### `JOINT_LEFT_INDEX_FINGER_PHALANX_DISTAL`

Значение `32` · Перечисление `Joint`

Дистальный сустав фаланги указательного пальца левой руки.

<a id="entry-29422fe519e21f"></a>

### `JOINT_LEFT_INDEX_FINGER_TIP`

Значение `33` · Перечисление `Joint`

Кончик сустава указательного пальца левой руки.

<a id="entry-961f15ef17a6e2"></a>

### `JOINT_LEFT_MIDDLE_FINGER_METACARPAL`

Значение `34` · Перечисление `Joint`

Пястный сустав среднего пальца левой руки.

<a id="entry-6b350b48a0e5a4"></a>

### `JOINT_LEFT_MIDDLE_FINGER_PHALANX_PROXIMAL`

Значение `35` · Перечисление `Joint`

Проксимальный сустав фаланги среднего пальца левой руки.

<a id="entry-3c63a5360cf6af"></a>

### `JOINT_LEFT_MIDDLE_FINGER_PHALANX_INTERMEDIATE`

Значение `36` · Перечисление `Joint`

Промежуточный сустав фаланги среднего пальца левой руки.

<a id="entry-b98d059845d978"></a>

### `JOINT_LEFT_MIDDLE_FINGER_PHALANX_DISTAL`

Значение `37` · Перечисление `Joint`

Дистальный сустав фаланги среднего пальца левой руки.

<a id="entry-6a56499ffb7791"></a>

### `JOINT_LEFT_MIDDLE_FINGER_TIP`

Значение `38` · Перечисление `Joint`

Кончик сустава среднего пальца левой руки.

<a id="entry-c9b72f23fc1157"></a>

### `JOINT_LEFT_RING_FINGER_METACARPAL`

Значение `39` · Перечисление `Joint`

Пястный сустав безымянного пальца левой руки.

<a id="entry-d3afe73c054b7d"></a>

### `JOINT_LEFT_RING_FINGER_PHALANX_PROXIMAL`

Значение `40` · Перечисление `Joint`

Проксимальный сустав фаланги безымянного пальца левой руки.

<a id="entry-ac296fea8eeaba"></a>

### `JOINT_LEFT_RING_FINGER_PHALANX_INTERMEDIATE`

Значение `41` · Перечисление `Joint`

Промежуточный сустав фаланги безымянного пальца левой руки.

<a id="entry-4fd6286a98acb3"></a>

### `JOINT_LEFT_RING_FINGER_PHALANX_DISTAL`

Значение `42` · Перечисление `Joint`

Дистальный сустав фаланги безымянного пальца левой руки.

<a id="entry-2d30182f69b6e9"></a>

### `JOINT_LEFT_RING_FINGER_TIP`

Значение `43` · Перечисление `Joint`

Кончик безымянного пальца левой руки.

<a id="entry-b79122bbaeb9dc"></a>

### `JOINT_LEFT_PINKY_FINGER_METACARPAL`

Значение `44` · Перечисление `Joint`

Пястно-запястный сустав мизинца левой руки.

<a id="entry-c7d12220771b87"></a>

### `JOINT_LEFT_PINKY_FINGER_PHALANX_PROXIMAL`

Значение `45` · Перечисление `Joint`

Проксимальный сустав фаланги мизинца левой руки.

<a id="entry-ed2ddd6f73f186"></a>

### `JOINT_LEFT_PINKY_FINGER_PHALANX_INTERMEDIATE`

Значение `46` · Перечисление `Joint`

Промежуточный сустав фаланги мизинца левой руки.

<a id="entry-1d4897f36a9236"></a>

### `JOINT_LEFT_PINKY_FINGER_PHALANX_DISTAL`

Значение `47` · Перечисление `Joint`

Дистальный сустав фаланги мизинца левой руки.

<a id="entry-78ae3f5eb0f1db"></a>

### `JOINT_LEFT_PINKY_FINGER_TIP`

Значение `48` · Перечисление `Joint`

Сустав кончика мизинца левой руки.

<a id="entry-a9641e5699af60"></a>

### `JOINT_RIGHT_HAND`

Значение `49` · Перечисление `Joint`

Сустав правой руки.

<a id="entry-28f5fa9e8e012e"></a>

### `JOINT_RIGHT_PALM`

Значение `50` · Перечисление `Joint`

Правый ладонный сустав.

<a id="entry-e9b611bedfe7e0"></a>

### `JOINT_RIGHT_WRIST`

Значение `51` · Перечисление `Joint`

Правый лучезапястный сустав.

<a id="entry-5b3e2ffb3d68f3"></a>

### `JOINT_RIGHT_THUMB_METACARPAL`

Значение `52` · Перечисление `Joint`

Пястно-запястный сустав большого пальца правой руки.

<a id="entry-5fdd841c6a1b3a"></a>

### `JOINT_RIGHT_THUMB_PHALANX_PROXIMAL`

Значение `53` · Перечисление `Joint`

Проксимальный сустав фаланги большого пальца правой руки.

<a id="entry-27de24dfbc0c61"></a>

### `JOINT_RIGHT_THUMB_PHALANX_DISTAL`

Значение `54` · Перечисление `Joint`

Дистальный сустав фаланги большого пальца правой руки.

<a id="entry-627f8e925f8384"></a>

### `JOINT_RIGHT_THUMB_TIP`

Значение `55` · Перечисление `Joint`

Кончик большого пальца правой руки.

<a id="entry-2dbeebf27dcb28"></a>

### `JOINT_RIGHT_INDEX_FINGER_METACARPAL`

Значение `56` · Перечисление `Joint`

Пястно-запястный сустав указательного пальца правой руки.

<a id="entry-d87dc017dc9918"></a>

### `JOINT_RIGHT_INDEX_FINGER_PHALANX_PROXIMAL`

Значение `57` · Перечисление `Joint`

Проксимальный сустав фаланги указательного пальца правой руки.

<a id="entry-c1fd62178147f7"></a>

### `JOINT_RIGHT_INDEX_FINGER_PHALANX_INTERMEDIATE`

Значение `58` · Перечисление `Joint`

Промежуточный сустав фаланги указательного пальца правой руки.

<a id="entry-f43b7037d33ba8"></a>

### `JOINT_RIGHT_INDEX_FINGER_PHALANX_DISTAL`

Значение `59` · Перечисление `Joint`

Дистальный сустав фаланги указательного пальца правой руки.

<a id="entry-e2f2da45a357f6"></a>

### `JOINT_RIGHT_INDEX_FINGER_TIP`

Значение `60` · Перечисление `Joint`

Кончик сустава указательного пальца правой руки.

<a id="entry-3db8c53a2fe12e"></a>

### `JOINT_RIGHT_MIDDLE_FINGER_METACARPAL`

Значение `61` · Перечисление `Joint`

Пястный сустав среднего пальца правой руки.

<a id="entry-bb8822608012d2"></a>

### `JOINT_RIGHT_MIDDLE_FINGER_PHALANX_PROXIMAL`

Значение `62` · Перечисление `Joint`

Проксимальный сустав фаланги среднего пальца правой руки.

<a id="entry-8fe804d2d302b0"></a>

### `JOINT_RIGHT_MIDDLE_FINGER_PHALANX_INTERMEDIATE`

Значение `63` · Перечисление `Joint`

Промежуточный сустав фаланги среднего пальца правой руки.

<a id="entry-183092f3d704d7"></a>

### `JOINT_RIGHT_MIDDLE_FINGER_PHALANX_DISTAL`

Значение `64` · Перечисление `Joint`

Дистальный сустав фаланги среднего пальца правой руки.

<a id="entry-2c603655dee8ad"></a>

### `JOINT_RIGHT_MIDDLE_FINGER_TIP`

Значение `65` · Перечисление `Joint`

Кончик сустава среднего пальца правой руки.

<a id="entry-4c4e5ff1f76797"></a>

### `JOINT_RIGHT_RING_FINGER_METACARPAL`

Значение `66` · Перечисление `Joint`

Пястно-запястный сустав безымянного пальца правой руки.

<a id="entry-7d675550df1bf4"></a>

### `JOINT_RIGHT_RING_FINGER_PHALANX_PROXIMAL`

Значение `67` · Перечисление `Joint`

Проксимальный сустав фаланги безымянного пальца правой руки.

<a id="entry-ead9878f8e1134"></a>

### `JOINT_RIGHT_RING_FINGER_PHALANX_INTERMEDIATE`

Значение `68` · Перечисление `Joint`

Промежуточный сустав фаланги безымянного пальца правой руки.

<a id="entry-15dbe8e9066684"></a>

### `JOINT_RIGHT_RING_FINGER_PHALANX_DISTAL`

Значение `69` · Перечисление `Joint`

Дистальный сустав фаланги безымянного пальца правой руки.

<a id="entry-dc6073e1840ccd"></a>

### `JOINT_RIGHT_RING_FINGER_TIP`

Значение `70` · Перечисление `Joint`

Кончик безымянного пальца правой руки.

<a id="entry-7dbb4eb587622d"></a>

### `JOINT_RIGHT_PINKY_FINGER_METACARPAL`

Значение `71` · Перечисление `Joint`

Пястно-запястный сустав мизинца правой руки.

<a id="entry-b9b21ef9ec1fd3"></a>

### `JOINT_RIGHT_PINKY_FINGER_PHALANX_PROXIMAL`

Значение `72` · Перечисление `Joint`

Проксимальный сустав фаланги мизинца правой руки.

<a id="entry-98b0e775be8d53"></a>

### `JOINT_RIGHT_PINKY_FINGER_PHALANX_INTERMEDIATE`

Значение `73` · Перечисление `Joint`

Промежуточный сустав фаланги мизинца правой руки.

<a id="entry-b0005f81c10daa"></a>

### `JOINT_RIGHT_PINKY_FINGER_PHALANX_DISTAL`

Значение `74` · Перечисление `Joint`

Дистальный сустав фаланги мизинца правой руки.

<a id="entry-be389912b538ae"></a>

### `JOINT_RIGHT_PINKY_FINGER_TIP`

Значение `75` · Перечисление `Joint`

Сустав кончика мизинца правой руки.

<a id="entry-bc527201e746c1"></a>

### `JOINT_LOWER_CHEST`

Значение `76` · Перечисление `Joint`

Нижний грудной сустав.

<a id="entry-1f2ee40e91c130"></a>

### `JOINT_LEFT_SCAPULA`

Значение `77` · Перечисление `Joint`

Левый лопаточный сустав.

<a id="entry-49043766801a6c"></a>

### `JOINT_LEFT_WRIST_TWIST`

Значение `78` · Перечисление `Joint`

Поворотный сустав левого запястья.

<a id="entry-1e6bf2b5940b86"></a>

### `JOINT_RIGHT_SCAPULA`

Значение `79` · Перечисление `Joint`

Правый лопаточный сустав.

<a id="entry-8211ea6e02c546"></a>

### `JOINT_RIGHT_WRIST_TWIST`

Значение `80` · Перечисление `Joint`

Поворотный сустав правого запястья.

<a id="entry-8146cccc9f1be2"></a>

### `JOINT_LEFT_FOOT_TWIST`

Значение `81` · Перечисление `Joint`

Поворотный сустав левой стопы.

<a id="entry-ff3a3712777a80"></a>

### `JOINT_LEFT_HEEL`

Значение `82` · Перечисление `Joint`

Левый пяточный сустав.

<a id="entry-c262497e777499"></a>

### `JOINT_LEFT_MIDDLE_FOOT`

Значение `83` · Перечисление `Joint`

Левый средний сустав стопы.

<a id="entry-17a5338e27df3c"></a>

### `JOINT_RIGHT_FOOT_TWIST`

Значение `84` · Перечисление `Joint`

Поворотный сустав правой стопы.

<a id="entry-349f16bf288552"></a>

### `JOINT_RIGHT_HEEL`

Значение `85` · Перечисление `Joint`

Правый пяточный сустав.

<a id="entry-904967926aba07"></a>

### `JOINT_RIGHT_MIDDLE_FOOT`

Значение `86` · Перечисление `Joint`

Правый средний сустав стопы.

<a id="entry-d21c4cdb3760aa"></a>

### `JOINT_MAX`

Значение `87` · Перечисление `Joint`

Представляет размер перечисления `Joint`.

<a id="entry-80000a0515aa55"></a>

### `JOINT_FLAG_ORIENTATION_VALID`

Значение `1` · Перечисление `JointFlags` · Битовая маска `true`

Данные об ориентации соединения верны.

<a id="entry-ac4c640ddb1157"></a>

### `JOINT_FLAG_ORIENTATION_TRACKED`

Значение `2` · Перечисление `JointFlags` · Битовая маска `true`

Ориентация сустава активно отслеживается. Не может быть установлена, если отслеживание временно потеряно.

<a id="entry-b59af4d66d9ccf"></a>

### `JOINT_FLAG_POSITION_VALID`

Значение `4` · Перечисление `JointFlags` · Битовая маска `true`

Данные о положении сустава верны.

<a id="entry-d8ef261ba628e1"></a>

### `JOINT_FLAG_POSITION_TRACKED`

Значение `8` · Перечисление `JointFlags` · Битовая маска `true`

Положение сустава активно отслеживается. Не может быть установлено, если отслеживание временно потеряно.

## Дополнительные методы в дампе Windows

<a id="entry-70ce8ba1da8ca5"></a>

### `set_has_tracking_data(has_data: bool) → void`

[xr_body_tracker.cpp, строка 158](../source/servers/6cbeefd1e96229.html#f3)

Записывает значение свойства `has_tracking_data`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3fca0078af25d2"></a>

### `get_has_tracking_data() → bool`

[xr_body_tracker.cpp, строка 162](../source/servers/6cbeefd1e96229.html#f4)

Возвращает значение свойства `has_tracking_data`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f80ea5bae93e78"></a>

### `set_body_flags(flags: bitfield::XRBodyTracker.BodyFlags) → void`

[xr_body_tracker.cpp, строка 166](../source/servers/6cbeefd1e96229.html#f5)

Записывает значение свойства `body_flags`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80db728ae5b523"></a>

### `get_body_flags() → bitfield::XRBodyTracker.BodyFlags`

[xr_body_tracker.cpp, строка 170](../source/servers/6cbeefd1e96229.html#f6)

Возвращает значение свойства `body_flags`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [servers/xr/xr_body_tracker.cpp](../source/servers/6cbeefd1e96229.html)
