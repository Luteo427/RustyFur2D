# Physics

[Алфавитный указатель](../Функции.md)

## physics_apply_angular_impulse

`physics_apply_angular_impulse(impulse)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция даст угловой импульс для случая объекта с помощью физики. Этот импульс установит угловое вращение по указанному количеству, игнорируя текущий крутящий момент, по существу установит количество "штунка", которое имеется в подставке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `impulse` | `Real` | Обязательный | Применяемый импульс (в ньютон-метровых метрах) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will give an angular impulse to a physics-enabled instance. This impulse will set the angular rotation by the amount given, ignoring the current torque, essentially setting the amount of "spin" that a fixture has.

`impulse` — The impulse (in Newton metres) to be applied

</details>

[Карточка темы](../Темы/Physics.md#p-3c9b1de73fef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_angular_impulse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_angular_impulse.htm)

## physics_apply_force

`physics_apply_force(xpos, ypos, xforce, yforce)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция применима к текущему случаю объекта с помощью физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xpos` | `Real` | Обязательный | Координаты x в комнате, где будет применяться сила |
| `ypos` | `Real` | Обязательный | Координаты y в комнате, где будет применяться сила |
| `xforce` | `Real` | Обязательный | x компонент вектора силы |
| `yforce` | `Real` | Обязательный | y компонент вектора силы |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function applies a force to the current physics-enabled instance.

`xpos` — The x coordinate in the room where the force will be applied

`ypos` — The y coordinate in the room where the force will be applied

`xforce` — The x component of the force vector

`yforce` — The y component of the force vector

</details>

**Особенности применения**

- Мир физики использует счетчики для всех своих расчетов, и соотношение пикселей на метр определено в Room Editor или physics_world_create.
- При работе с физикой нужно применять не только гравитация к объектам, но и силы.
- В приведенном выше примере весенний объект на дне создал силу на шаровом объекте, чтобы он двигался в другом направлении.

[Карточка темы](../Темы/Physics.md#p-417a14661452) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_force.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_force.htm)

## physics_apply_impulse

`physics_apply_impulse(xpos, ypos, ximpulse, yimpulse)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция применима к импульсу в текущем случае объекта с помощью физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xpos` | `Real` | Обязательный | x координаты в комнате, где будет подаваться импульс |
| `ypos` | `Real` | Обязательный | Координаты y в комнате, где будет применяться импульс |
| `ximpulse` | `Real` | Обязательный | x компонент импульсного вектора |
| `yimpulse` | `Real` | Обязательный | y компонент импульсного вектора |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function applies an impulse to the current physics-enabled instance.

`xpos` — The x coordinate in the room where the impulse will be applied

`ypos` — The y coordinate in the room where the impulse will be applied

`ximpulse` — The x component of the impulse vector

`yimpulse` — The y component of the impulse vector

</details>

**Особенности применения**

- Мир физики использует счетчики для всех своих расчетов, и соотношение пикселей на метр определено в Room Editor или physics_world_create.
- Вы не только можете применить силу и гравитацию к объекту с физикой в GameMaker году, но и вы можете применить импульс.
- Примените физико-импульсный пример, как вы видите, игрок нажимал на мяч и это дало ему импульс двигаться в верхнюю правую сторону, крутясь по ходу.

[Карточка темы](../Темы/Physics.md#p-bb07a1541d2b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_impulse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_impulse.htm)

## physics_apply_local_force

`physics_apply_local_force(xlocal, ylocal, xforce, yforce)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция распространяется на местную силу на текущий экземпляр объекта с помощью физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xlocal` | `Real` | Обязательный | Координаты x относительно места применения силы |
| `ylocal` | `Real` | Обязательный | Координаты y относительно места применения силы |
| `xforce` | `Real` | Обязательный | x компонент вектора силы |
| `yforce` | `Real` | Обязательный | y компонент вектора силы |

Подсказка имён компилятора — `physics_apply_local_force(xlocal, ylocal, xforce_local, yforce_local)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function applies a local force to the current physics-enabled instance.

`xlocal` — The x coordinate relative to the origin where the force will be applied

`ylocal` — The y coordinate relative to the origin where the force will be applied

`xforce` — The x component of the force vector

`yforce` — The y component of the force vector

</details>

**Особенности применения**

- Мир физики использует счетчики для всех своих расчетов, и соотношение пикселей на метр определено в Room Editor или physics_world_create.
- Другой способ применения силы в мире физики — применить ее на местном уровне к объекту.
- Как вы видите, координаты x местная и y местная координаты рассчитываются на основе положения оси, которое всегда рассматривается как происхождение объекта (0, 0), так что независимо от того, где в комнате объект будет, x местная и y местная всегда будут одинаковыми.

[Карточка темы](../Темы/Physics.md#p-08100ea37da2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_force.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_force.htm)

## physics_apply_local_impulse

`physics_apply_local_impulse(xpos, ypos, ximpulse, yimpulse)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция применяется к местному импульсу в текущем случае объекта с помощью физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xpos` | `Real` | Обязательный | Координаты x относительно места начала приложения импульса |
| `ypos` | `Real` | Обязательный | Координаты y относительно места начала применения импульса |
| `ximpulse` | `Real` | Обязательный | x компонент импульсного вектора (относительно координат xpos) |
| `yimpulse` | `Real` | Обязательный | y компонент импульсного вектора (относительно координат Y') |

Подсказка имён компилятора — `physics_apply_local_impulse(xlocal, ylocal, ximpulse_local, yimpulse_local)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function applies a local impulse to the current physics-enabled instance.

`xpos` — The x coordinate relative to the origin where the impulse will be applied

`ypos` — The y coordinate relative to the origin where the impulse will be applied

`ximpulse` — The x component of the impulse vector (relative to the xpos coordinate)

`yimpulse` — The y component of the impulse vector (relative to the ypos coordinate)

</details>

**Особенности применения**

- Мир физики использует счетчики для всех своих расчетов, и соотношение пикселей на метр определено в Room Editor или physics_world_create.
- Вы не только можете применить силу и гравитацию к объекту с физикой в GameMaker году, но и вы можете применить импульс.
- Примените локальный физико-импульсный пример, как видите, лягушка в образе получает импульс внизу, чтобы сделать его "прыжок".

[Карточка темы](../Темы/Physics.md#p-d1ea9ac3075b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_impulse.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_local_impulse.htm)

## physics_apply_torque

`physics_apply_torque(torque)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция приводит крутящий момент в данном случае объекта с помощью физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `torque` | `Real` | Обязательный | Крутящий момент (в ньютон-метровах), подлежащий применению |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function applies a torque to the given physics-enabled instance.

`torque` — The torque (in Newton metres) to be applied

</details>

**Особенности применения**

- Когда мы говорим о крутящем моменте, мы обычно говорим о склонности силы или импульса к вращению объекта о его центре массы, но в GameMaker вы также можете применять крутящий момент независимо к объекту, что заставляет его вращаться в данном направлении.
- Как видите, количество крутящего момента, которое нужно для вращения объекта, зависит от его основной массы и инерции.

[Карточка темы](../Темы/Physics.md#p-e253d5520c74) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_torque.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Forces/physics_apply_torque.htm)

## physics_debug

`physics_debug(enable)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для отладки сообщений и ошибок физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `enable` | `Bool` | Обязательный | Отключить ошибки и сообщения |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to toggle physics debug messages and errors.

`enable` — Enable or Disable errors and messages

</details>

**Особенности применения**

- По умолчанию, физики не являются выходными.

[Карточка темы](../Темы/Physics.md#p-00d779cecbd9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_debug.htm)

## physics_draw_debug

`physics_draw_debug()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция отладывает визуальное представление текущего объекта с помощью физики.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function debug-draws a visual representation of the current physics-enabled instance.

</details>

**Особенности применения**

- При создании физики в GameMaker году часто важно иметь визуальное представление о том, что происходит с объектом.
- Следует отметить, что для этой работы она должна быть в Draw случае объекта, и она будет нарисована с использованием нынешнего цвета рисунка.

[Карточка темы](../Темы/Physics.md#p-4e8c563a1e9e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_draw_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_draw_debug.htm)

## physics_fixture_add_point

`physics_fixture_add_point(fixture, xpos, ypos)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет точки многоугольника, которые ранее были установлены на арматуру с использованием либо физики_фиксации_сета_полигона_формы(), либо может использоваться для добавления точек в цепь реберного крепления с использованием функции физики_фиксации_сети_цепной_шапе(). Следует отметить, что для многоугольной формы точки относятся к происхождению крепления, причем центром является (0, 0) положение оси x/y, а последующие координаты рассчитываются как обычно в GameMaker, причем вниз/правый является +x,+y и вверх/лево = x,y.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `xpos` | `Real` | Обязательный | x положение точки (по отношению к исходному значению зажимной арматуры для многоугольников) |
| `ypos` | `Real` | Обязательный | положение y точки (по отношению к происхождению зажимной арматуры для многоугольников) |

Подсказка имён компилятора — `physics_fixture_add_point(fixture, local_x, local_y)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines the points of a polygon which has previously been set to the fixture using either physics_fixture_set_polygon_shape() or it can be used to add points to a chain of edge fixtures using the function physics_fixture_set_chain_shape(). Note that for a polygon shape, the points are relative to the origin of the fixture, with the (0, 0) position of the x/y axis being the centre, and the subsequent coordinates being calculated as usual in GameMaker with down/right being +x,+y and up/left being -x,-y.

`fixture` — the index of the fixture

`xpos` — the x position of the point (relative to the fixture origin for polygon shapes)

`ypos` — the y position of the point (relative to the fixture origin for polygon shapes)

</details>

**Особенности применения**

- Вот пример, который поможет вам визуализировать этот процесс:
- Как вы видите, любой простой выпуклый многоугольник может быть смоделирован таким образом, но в данный момент колхозные многоугольники не поддерживаются.
- Для цепных форм, которые представляют собой просто ряд соединенных форм края, эта функция будет устанавливать точку как "соединение" для сцепления краев вместе в.

[Карточка темы](../Темы/Physics.md#p-d7cffee72cb2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_add_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_add_point.htm)

## physics_fixture_bind

`physics_fixture_bind(fixture, target)` → `Id.PhysicsFixtureBound`

**Статус** — Pure=`false`.

Эта функция связывает данное зажимное приспособление с данным объектом или объектом и возвращает идентификационный номер зажимного приспособления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | зажимное приспособление, которое должно быть связано |
| `target` | `Id.Instance,Asset.GMObject,Constant.Other,Constant.All` | Обязательный | - экземпляр объекта, который должен получить зажимное приспособление (может быть идентификатором объекта, идентификатором объекта, другим или всем) |

Подсказка имён компилятора — `physics_fixture_bind(fixture, obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function binds the given fixture to the given target object or instance and returns the ID of the bound fixture.

`fixture` — the fixture that is to be bound

`target` — the target instance that is to receive the fixture (can be an instance id, an object id, other, or all)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Фиксаторы следует удалять, когда они больше не нужны, поскольку их неспособность сделать это может вызвать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.
- Как только мы определим нашу арматуру, она должна быть привязана к объекту.
- Зажимное приспособление должно быть привязано к объекту, причем центр массы должен находиться в месте происхождения объекта, а зажимные приспособления многоугольников должны быть связаны в зависимости от положения точек относительно места происхождения.
- Функция также возвращает уникальное значение "id" для соединенной арматуры (а не сама арматура), которое затем может быть использовано для удаления ("un-bend") физики свойств из объекта с использованием функции physics_remove_fixture.

[Карточка темы](../Темы/Physics.md#p-1fb047d2e632) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind.htm)

## physics_fixture_bind_ext

`physics_fixture_bind_ext(fixture, target, xoffset, yoffset)` → `Id.PhysicsFixtureBound`

**Статус** — Pure=`false`.

Эта функция связывает данное зажимное приспособление с данным целевым объектом или объектом при перемешивании и возвращает идентификатор соответствующего зажимного приспособления. Обратите внимание, что зажимное приспособление может поддерживать только одно зажимное приспособление, поскольку добавление нескольких загибаний в одно зажимное приспособление не поддерживается зажимным устройством 2D.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | зажимное приспособление, которое должно быть связано |
| `target` | `Id.Instance,Asset.GMObject,Constant.Other,Constant.All` | Обязательный | - экземпляр объекта, который должен получить зажимное приспособление (может быть идентификатором объекта, идентификатором объекта, другим или всем) |
| `xoffset` | `Real` | Обязательный | зазор вдоль оси x |
| `yoffset` | `Real` | Обязательный | Смещение вдоль оси y |

Подсказка имён компилятора — `physics_fixture_bind_ext(fixture, obj, xo, yo)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function binds the given fixture to the given target object or instance at an offset and returns the ID of the bound fixture. Note that a fixture can only support a single offset, as adding multiple offsets to a single fixture is not supported by Box2D.

`fixture` — the fixture that is to be bound

`target` — the target instance that is to receive the fixture (can be an instance id, an object id, other, or all)

`xoffset` — the offset along the x-axis

`yoffset` — the offset along the y-axis

</details>

**Особенности применения**

- Зажимное приспособление может обеспечивать только одно зачетное устройство, поскольку добавление нескольких зазоров в одно зажимное приспособление не поддерживается за счет зажимного устройства.
- ПРИМЕЧАНИЕ Фиксаторы следует удалять, когда они больше не нужны, поскольку их неспособность сделать это может вызвать утечку памяти, которая замедляет и в конечном итоге разрушит вашу игру.
- Как только мы определим нашу арматуру, она должна быть привязана к объекту.
- Как правило, зажимное приспособление будет привязано к объекту с центром массы, расположенным в месте происхождения объекта, однако это не всегда то, что вы требуете, и поэтому эта функция также позволяет вам отрегулировать положение x и y, где зажимное приспособление связано определенным количеством (если вы не требуете этого, используйте вместо этого physics_fixture_bind).

[Карточка темы](../Темы/Physics.md#p-e9c1f406bfb9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_bind_ext.htm)

## physics_fixture_create

`physics_fixture_create()` → `Id.PhysicsFixture`

**Статус** — Pure=`false`.

Эта функция создает новую физику.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new physics fixture.

</details>

**Особенности применения**

- Вы можете определить только крепление в комнате, где установлена физика.

[Карточка темы](../Темы/Physics.md#p-be24e69a48ef) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_create.htm)

## physics_fixture_delete

`physics_fixture_delete(fixture)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет данное зажимное приспособление, освобождая используемую им память.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | зажимное приспособление, которое должно быть удалено из памяти |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function deletes the given fixture, freeing the memory it is using.

`fixture` — the fixture that is to be deleted from memory

</details>

**Особенности применения**

- Поскольку после того, как зажимная арматура была привязана к объекту, который сохраняет свойства зажимной арматуры, мы можем удалить зажимную арматуру из памяти с этой функцией, особенно если мы больше не планируем использовать ее снова.

[Карточка темы](../Темы/Physics.md#p-367a4711a6ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_delete.htm)

## physics_fixture_set_angular_damping

`physics_fixture_set_angular_damping(fixture, damping)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает угловое демпфирование данного приспособления. Обычно вы используете значение демпинга между 0 и 1, но вы можете использовать любое неотрицательное значение, если это необходимо.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `damping` | `Real` | Обязательный | угловое демпфирование фиксирующего приспособления, обычно между 0 и 1 |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the angular damping of the given fixture. Normally you will use a damping value between 0 and 1, but you can use any non-negative value if required.

`fixture` — the index of the fixture

`damping` — the angular damping of the fixture, usually between 0 and 1

</details>

**Особенности применения**

- Если вы думаете о каком-либо вращающемся объекте в "реальном мире", если только он не имеет мотор или находится в космосе, он замедляется со временем из-за влияния внешних сил (как трение с воздухом вокруг него).

[Карточка темы](../Темы/Physics.md#p-0900163ea142) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_angular_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_angular_damping.htm)

## physics_fixture_set_awake

`physics_fixture_set_awake(fixture, flag)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет, должна ли данная физика быть "всыхать" (будь то обработка событий и взаимодействие с окружающими объектами).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | id соединенного крепления |
| `flag` | `Bool` | Обязательный | 7.3.5.1 независимо от того, проснулась ли арматура (true) или нет (false) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets whether the given physics fixture should be "awake" (whether it is processing events and interacting with the surrounding instances).

`fixture` — the id of the bound fixture

`flag` — whether the fixture is awake (true) or not (false)

</details>

**Особенности применения**

- Когда вы открываете комнату с физикой, или связываете крепежные приспособления с предметными камерами, крепление всегда считается "пробуждением"...

[Карточка темы](../Темы/Physics.md#p-8c3fb34452af) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_awake.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_awake.htm)

## physics_fixture_set_box_shape

`physics_fixture_set_box_shape(fixture, half_width, half_height)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет форму коробки для данного приспособления. Она занимает половину ширины и высоты, поскольку физика использует это значение гораздо больше, чем вся ширина/высота для определения таких вещей, как столкновения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `half_width` | `Real` | Обязательный | - полуширины ящика |
| `half_height` | `Real` | Обязательный | на полвысоту ящика |

Подсказка имён компилятора — `physics_fixture_set_box_shape(fixture, halfWidth, halfHeight)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines a box shape for the given fixture. It takes the half width and height as the physics world uses this value far more than whole width/height values to determine things like collisions.

`fixture` — the index of the fixture

`half_width` — the half width of the box

`half_height` — the half height of the box

</details>

[Карточка темы](../Темы/Physics.md#p-94371547312e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_box_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_box_shape.htm)

## physics_fixture_set_chain_shape

`physics_fixture_set_chain_shape(fixture, loop)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция предписывает данной арматуре использовать "цепную" форму, состоящую из нескольких точек, соединенных с помощью контуров края. Эти точки указаны после вызова этой функции с использованием physics_fixture_add_point().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2 Индекс фиксирующей арматуры |
| `loop` | `Bool` | Обязательный | Закрыть цепочку (true) или нет (false). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function tells the given fixture to use a "chain" shape, which consists of a number of points that are connected using edge shapes. The points are specified after calling this function using physics_fixture_add_point().

`fixture` — The index of the fixture

`loop` — Whether to close the chain (true) or not (false).

</details>

**Особенности применения**

- Функция принимает индекс (ID) зажимного приспособления и вы можете указать ему петлю или нет.
- При создании цепной арматуры вы должны дать ей по крайней мере две точки, но вы не ограничены в количестве последующих точек, которые вы можете добавить для создания готовой арматуры.

[Карточка темы](../Темы/Physics.md#p-32a9528c0ea6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_chain_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_chain_shape.htm)

## physics_fixture_set_circle_shape

`physics_fixture_set_circle_shape(fixture, rad)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет форму окружности для вашей арматуры с радиусом, определенным аргументом "рад".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `rad` | `Real` | Обязательный | радиус окружности |

Подсказка имён компилятора — `physics_fixture_set_circle_shape(fixture, circleRadius)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines a circle shape for your fixture with a radius defined by the argument "rad".

`fixture` — the index of the fixture

`rad` — radius of the circle

</details>

[Карточка темы](../Темы/Physics.md#p-aaae84afbdbc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_circle_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_circle_shape.htm)

## physics_fixture_set_collision_group

`physics_fixture_set_collision_group(fixture, group)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция присваивает группу столкновения данной арматуре.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | зажимное приспособление, которое должно быть связано |
| `group` | `Real` | Обязательный | группа, которой присваивается это приспособление (либо положительное значение, 0, либо отрицательное значение) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function assigns a collision group to the given fixture.

`fixture` — the fixture that is to be bound

`group` — the group that this fixture is assigned to (either a positive value, 0, or a negative value)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Значения для группы столкновения могут варьироваться от -32 768 до 32 767 (оба эти значения являются инклюзивными).
- После создания своей арматуры вы можете определить ее как часть группы столкновения.
- Как вы видите, создание групп столкновений может быть очень полезным для создания сложных физических тел, которые взаимодействуют с окружающим их физическим миром, но не друг с другом.

[Карточка темы](../Темы/Physics.md#p-0e1d288aeea3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_collision_group.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_collision_group.htm)

## physics_fixture_set_density

`physics_fixture_set_density(fixture, density)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет плотность данной физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `density` | `Real` | Обязательный | плотность фиксирующего приспособления, рассчитанная по кг/м2 |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the density of the given physics fixture.

`fixture` — the index of the fixture

`density` — the density of the fixture calculated as kg/m²

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Если вы хотите, чтобы объект, который будет получать крепление, был статичным (т.е. неподвижным в мире игры), то плотность должна быть установлена на 0, что по сути дает ему бесконечное значение плотности.
- ПРИМЕЧАНИЕ Статическая арматура может быть сделана кинематической (т.е. она может двигаться, но без воздействия силы или гравитации) путем обеспечения ее плотности 0, а затем установки phy_speed_x, phy_speed_y или phy_angular_velocity переменных.
- Плотность чего-то определяется как его масса на единицу объема, что в основном означает, сколько массы перегружено в пространство, которое оно занимает в мире.
- В мире физики GameMaker 2D масса рассчитывается для вас автоматически на основе вводимых значений плотности и площади поверхности формы, которую вы определяете для крепления.

[Карточка темы](../Темы/Physics.md#p-c448ae67c3e0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_density.htm)

## physics_fixture_set_edge_shape

`physics_fixture_set_edge_shape(fixture, local_x1, local_y1, local_x2, local_y2)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет "линейную" форму данного приспособления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `local_x1` | `Real` | Обязательный | Начало x положения для края |
| `local_y1` | `Real` | Обязательный | Положение для края |
| `local_x2` | `Real` | Обязательный | Положение конца x для края |
| `local_y2` | `Real` | Обязательный | Положение конца у для края |

Подсказка имён компилятора — `physics_fixture_set_edge_shape(fixture, x1,y1,x2,y2)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function defines an "edge" shape for the given fixture.

`fixture` — the index of the fixture

`local_x1` — start x position for the edge

`local_y1` — start y position for the edge

`local_x2` — end x position for the edge

`local_y2` — end y position for the edge

</details>

**Особенности применения**

- Форма края - это просто линия, которая вызовет столкновение, когда другие приспособления пересекают его и могут быть очень полезны для образования (например) местности или для создания границ вокруг комнаты.

[Карточка темы](../Темы/Physics.md#p-9ecf91bac165) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_edge_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_edge_shape.htm)

## physics_fixture_set_friction

`physics_fixture_set_friction(fixture, friction)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает трение данного физического приспособления. Обратите внимание, что трение обычно устанавливается на значение 0-1, но вы можете использовать любое неотрицательное значение, если это требуется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `friction` | `Real` | Обязательный | тресновывание зажимного приспособления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the friction of the given physics fixture. Note that the friction is usually set to a value between 0 and 1, but you can use any non-negative value if required.

`fixture` — the index of the fixture

`friction` — the friction of the fixture

</details>

**Особенности применения**

- Фрагмент — это сила, которая сопротивляется относительному движению вещественных элементов, скользящих друг против друга, что в мире физики GameMaker переводится как потеря импульса, вызванная столкновением двух образцов объекта с привязкой к ним.

[Карточка темы](../Темы/Physics.md#p-d066e2bd1a0d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_friction.htm)

## physics_fixture_set_kinematic

`physics_fixture_set_kinematic(fixture)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает кинематическую фиксацию (коэффициент кинематического элемента не будет затрагиваться какими-либо силами).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the given physics fixture to be kinematic (a kinematic fixture will not be affected by any forces).

`fixture` — the index of the fixture

</details>

**Особенности применения**

- В физико-ориентированной игре будут определенные примеры объектов, которые вы хотите передвигать, но не хотите, чтобы на них действовали такие силы, как гравитация, или силы, возникающие в результате столкновений с динамическими объектами (подумайте о движущихся платформах в платформе, например).

[Карточка темы](../Темы/Physics.md#p-4a572da62446) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_kinematic.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_kinematic.htm)

## physics_fixture_set_linear_damping

`physics_fixture_set_linear_damping(fixture, damping)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает линейное демпфирование данного приспособления. Параметры дампинга должны быть между 0 и бесконечностью, при 0 без демпинга, и бесконечность означает полное демпферирование. Обычно вы используете значение демпфирования между 0 и 1, но вы можете использовать любое неотрицательное значение, если потребуется.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `damping` | `Real` | Обязательный | - демпфирование арматуры, обычно между 0 и 1 |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the linear damping of the given fixture. Damping parameters should be between 0 and infinity, with 0 meaning no damping, and infinity meaning full damping. Normally you will use a damping value between 0 and 1, but you can use any non-negative value if required.

`fixture` — the index of the fixture

`damping` — the damping of the fixture, usually between 0 and 1

</details>

**Особенности применения**

- Дампинг используется для снижения мировой скорости физики образцов объектов и отличается от трения в том смысле, что трение происходит только тогда, когда соприкасаются два случая объекта с арматурой.
- Линейный трамплер-прибор должен быть между 0 и бесконечностью, причем 0 означает отсутствие демпинга, а бесконечность означает полное демпферирование.

[Карточка темы](../Темы/Physics.md#p-ebabe090f924) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_linear_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_linear_damping.htm)

## physics_fixture_set_polygon_shape

`physics_fixture_set_polygon_shape(fixture)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция предписывает данной арматуре использовать форму многоугольника. Точки должны быть указаны после вызова этой функции с использованием physics_fixture_add_point().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function tells the given fixture to use a polygon shape. The points must be specified after calling this function using physics_fixture_add_point().

`fixture` — the index of the fixture

</details>

**Особенности применения**

- Обратите внимание, что многоугольник закрыт, когда арматура связана с объектом.

[Карточка темы](../Темы/Physics.md#p-32926ec85994) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_polygon_shape.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_polygon_shape.htm)

## physics_fixture_set_restitution

`physics_fixture_set_restitution(fixture, restitution)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает реституцию данной физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2 Индекс фиксирующей арматуры |
| `restitution` | `Real` | Обязательный | Реституция арматуры (обычно между 0 и 1) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the restitution of the given physics fixture.

`fixture` — The index of the fixture

`restitution` — The restitution of the fixture (usually between 0 and 1)

</details>

**Особенности применения**

- В физике реституция определяется как "возвращение объекта или системы в первоначальное состояние после эластичной деформации", но поскольку приспособления в GameMaker являются действительно жесткими телами и не могут быть деформированы, реституция на самом деле является способом сказать, насколько "бансией" является эта арматура.

[Карточка темы](../Темы/Physics.md#p-565b0e6d1adf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_restitution.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_restitution.htm)

## physics_fixture_set_sensor

`physics_fixture_set_sensor(fixture, state)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет, должно ли данное приспособление быть датчиком.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixture` | Обязательный | 4.2.4 индекс фиксирующей арматуры |
| `state` | `Bool` | Обязательный | - является ли зажимное приспособление датчиком (true) или нет (false) |

Подсказка имён компилятора — `physics_fixture_set_sensor(fixture, sensorState)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets whether the given fixture should be a sensor.

`fixture` — the index of the fixture

`state` — whether a fixture is a sensor (true) or not (false)

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Сенсоры будут снимать столкновение, когда столкновение происходит только первым, что означает, что вы не получаете поток столкновений, поскольку оба тела продолжают пересекаться (что обычно происходит). Если они перестают перекрываться и перекрываться впоследствии, то произойдет еще одно столкновение.
- Иногда вы хотите, чтобы ваша игра обнаружила и узнала, когда два объектных случая с креплением вступают в коллизию, но не имеет никакой физической реакции на столкновение.

[Карточка темы](../Темы/Physics.md#p-b0aa667bd67f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_sensor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_fixture_set_sensor.htm)

## physics_get_density

`physics_get_density(fixture)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает плотность данного соединенного приспособления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | - идентификационный номер привязочного приспособления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the density of the given bound fixture.

`fixture` — the ID of the bound fixture

</details>

**Особенности применения**

- Когда вы прикрепляете крепление к объекту, используя physics_fixture_bind, это возвращает "ID" для соединенного приспособления.

[Карточка темы](../Темы/Physics.md#p-76a24ab3be57) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_density.htm)

## physics_get_friction

`physics_get_friction(fixture)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает значение трения данного соединенного приспособления (а не "базового" крепления).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | Идентификатор привязочного приспособления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the friction value of the given bound fixture (not the "base" fixture).

</details>

[Карточка темы](../Темы/Physics.md#p-d41774702dc1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_friction.htm)

## physics_get_restitution

`physics_get_restitution(fixture)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает возврат данной привязки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | - идентификационный номер привязочного приспособления |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the restitution of the given bound fixture.

`fixture` — the ID of the bound fixture

</details>

**Особенности применения**

- Когда вы прикрепляете крепление к объекту, используя physics_fixture_bind, это возвращает "ID" для соединенного приспособления.

[Карточка темы](../Темы/Physics.md#p-95ab7f293a80) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_restitution.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_get_restitution.htm)

## physics_joint_delete

`physics_joint_delete(joint)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет данный физический сустав.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `joint` | `Id.PhysicsJoint` | Обязательный | Указатель сустава, который вы хотите исключить |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function deletes the given physics joint.

`joint` — The index of the joint that you wish to delete

</details>

**Особенности применения**

- После того, как суставом связаны два случая объекта с представлениями физики, он может быть удален в любое время.
- Следует также отметить, что в случае уничтожения объекта, являющегося частью сустава передач, сустав передачи следует исключить с помощью этой функции до любой из точек с объектом, задействованным в формировании передачи (но остальные сцепки будут удалены автоматически), например в случае разрушения объекта.

[Карточка темы](../Темы/Physics.md#p-500df75a12dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_delete.htm)

## physics_joint_distance_create

`physics_joint_distance_create(inst1, inst2, w_anchor1_x, w_anchor1_y, w_anchor2_x, w_anchor2_y, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает дистанционное сустав между двумя точками физики. Расстояние является одним из самых простых суставов и говорит, что расстояние между двумя точками на двух точках объекта должно быть постоянным.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `w_anchor1_x` | `Real` | Обязательный | Первая х координаты для сустава, внутри мира игр |
| `w_anchor1_y` | `Real` | Обязательный | Первая y координируется для общего, внутри игрового мира |
| `w_anchor2_x` | `Real` | Обязательный | Вторая х координаты для совместного, внутри игрового мира |
| `w_anchor2_y` | `Real` | Обязательный | вторая y координаты для сустава, в мире игр |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_distance_create(inst1, inst2, anchor_1_x, anchor_1_y, anchor_2_x, anchor_2_y, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a distance joint between two physics instances. A distance joint is one of the simplest joints and says that the distance between two points on two instances must be constant.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`w_anchor1_x` — The first x coordinate for the joint, within the game world

`w_anchor1_y` — The first y coordinate for the joint, within the game world

`w_anchor2_x` — The second x coordinate for the joint, within the game world

`w_anchor2_y` — the second y coordinate for the joint, within the game world

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Один из самых простых суставов - это дистанционный сустав, в котором говорится, что расстояние между двумя точками на двух точках объекта должно быть постоянным.
- Как вы видите, якорные точки указаны как координаты комнаты, поэтому при их определении необходимо проявлять осторожность, особенно если объект создается одновременно с суставами, а не помещается в комнату через Room Editor.

[Карточка темы](../Темы/Physics.md#p-1494073a3400) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_distance_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_distance_create.htm)

## physics_joint_enable_motor

`physics_joint_enable_motor(joint, motor)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет, можно ли включить или отключить двигатель на физике с помощью двигателя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `joint` | `Id.PhysicsJoint` | Обязательный | Соединение, которое вы хотите включить или отключить двигатель |
| `motor` | `Bool` | Обязательный | Захотите ли вы включить двигатель (true) или выключить его (false) |

Подсказка имён компилятора — `physics_joint_enable_motor(joint, motorState)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets whether to enable or disable the motor on a physics joint that has a motor.

`joint` — The joint that you wish to enable or disable the motor on

`motor` — Whether you wish to turn the motor on (true) or off (false)

</details>

**Особенности применения**

- Если у вас есть сустав с двигателем (призматический или революционный), вы можете включить или выключить двигатель в зависимости от переменных и условий игры.

[Карточка темы](../Темы/Physics.md#p-b6a1d23fc336) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_enable_motor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_enable_motor.htm)

## physics_joint_friction_create

`physics_joint_friction_create(inst1, inst2, anchor_x, anchor_y, max_force, max_torque, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает фрикционное сустав между двумя точками физики. фрикционный сустав немного отличается от всех других суставов в физико-моделировании в том смысле, что создаваемое соединение не ограничит положение или движение объекта, а скорее их скорость и вращение.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `anchor_x` | `Real` | Обязательный | Х координаты для совместного, внутри игрового мира |
| `anchor_y` | `Real` | Обязательный | y координируется для общего, внутри игрового мира |
| `max_force` | `Real` | Обязательный | Максимальное усилие трения, которое будет применяться |
| `max_torque` | `Real` | Обязательный | Максимальное усилие вращения, которое будет применяться |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_friction_create(inst1, inst2, anchor_x, anchor_y, max_force, max_torque, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a friction joint between two physics instances. A friction joint is a bit different to all other joints in the physics simulation in that the connection created will not constrain the instances' position or movement, but rather their speed and rotation.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`anchor_x` — The x coordinate for the joint, within the game world

`anchor_y` — The y coordinate for the joint, within the game world

`max_force` — The maximum frictional force that will be applied

`max_torque` — The maximum rotational force that will be applied

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Треугольное сустав немного отличается от всех других суставов в физико-моделировании в том смысле, что создаваемое соединение не ограничит положение или движение объекта, а скорее их скорость и вращение.
- Как и большинство других суставов, вы предлагаете объектные примеры для объединения, а также место для создания сустава внутри комнаты.

[Карточка темы](../Темы/Physics.md#p-c5d3aff8a2c1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_friction_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_friction_create.htm)

## physics_joint_gear_create

`physics_joint_gear_create(inst1, inst2, joint_1, joint_2, ratio)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает сустав передачи между двумя камерами физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `joint_1` | `Id.PhysicsJoint` | Обязательный | Предопределенный революционный сустав |
| `joint_2` | `Id.PhysicsJoint` | Обязательный | Предопределенный революционный или призмальный сустав |
| `ratio` | `Real` | Обязательный | Установить коэффициент скорости между двумя суставами |

Подсказка имён компилятора — `physics_joint_gear_create(inst1, inst2, revoluteJoint, prismaticJoint, ratio)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a gear joint between two physics instances.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`joint_1` — A previously defined revolute joint

`joint_2` — A previously defined revolute or prismatic joint

`ratio` — Set the velocity ratio between the two joints

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Если вам нужно удалить один из двух образцов, которые связаны с суставом передач (или просто удалить их суставы), то сначала вы должны удалить сустав передач с использованием physics_joint_delete, иначе вы получите ошибку!
- Если вы хотите создать сложное механическое устройство, вы можете использовать передачу.
- Что происходит?

[Карточка темы](../Темы/Physics.md#p-fa1287172330) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_gear_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_gear_create.htm)

## physics_joint_get_value

`physics_joint_get_value(joint, value)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение совместного имущества, соответствующего данной константе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `joint` | `Id.PhysicsJoint` | Обязательный | Индекс сустава, который вы хотите проверить |
| `value` | `Constant.PhysicsJointProperty` | Обязательный | Константа для суставного имущества, которое вы хотите проверить |

Подсказка имён компилятора — `physics_joint_get_value(joint, field)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the value of the joint property corresponding to the given joint constant.

`joint` — The index of the joint that you wish to test

`value` — The constant for the joint property that you wish to test

</details>

**Особенности применения**

- Используя серию предопределенных констант, вы можете попросить GameMaker рассказать вам несколько вещей о состоянии любого конкретного сустава.
- Если не существует собственности (например, если вы проверяете гребной сустав для призматического перевода), то 0 будет обратным значением.

[Карточка темы](../Темы/Physics.md#p-01d29865807f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_get_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_get_value.htm)

## physics_joint_prismatic_create

`physics_joint_prismatic_create(inst1, inst2, w_anchor_x, w_anchor_y, w_axis_x, w_axis_y, lower_trans_limit, upper_trans_limit, limit, max_motor_force, motor_speed, motor, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает призматическое сустав между двумя точками физики. Как и революционный сустав, призматический сустав имеет только одну степень свободы, но с этим суставом он направлен по отношению к оси, а не вращение и фактически предотвращает любую форму вращения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `w_anchor_x` | `Real` | Обязательный | Х координирует место, где сустав крепится, в мире игр |
| `w_anchor_y` | `Real` | Обязательный | У координируется, где сустав крепится, в мире игр |
| `w_axis_x` | `Real` | Обязательный | x компонент вектора оси |
| `w_axis_y` | `Real` | Обязательный | Компонент y вектора оси |
| `lower_trans_limit` | `Real` | Обязательный | Нижний допустимый предел для совместного движения |
| `upper_trans_limit` | `Real` | Обязательный | Нижний допустимый предел для совместного движения |
| `limit` | `Bool` | Обязательный | Ограничить движение сустава (true) или нет (false) |
| `max_motor_force` | `Real` | Обязательный | Устанавливает максимальную скорость движения двигателя |
| `motor_speed` | `Real` | Обязательный | Это скорость, с которой должен двигаться двигатель. |
| `motor` | `Bool` | Обязательный | Должен ли двигатель быть активным (true) или нет (false) |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_prismatic_create(inst1, inst2, anchor_x, anchor_y, axis_x, axis_y, lower_translation_limit, upper_translation_limit, enable_limit, max_motor_force, motor_speed, enable_motor, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a prismatic joint between two physics instances. Like a revolute joint, the prismatic joint only has one degree of freedom, but with this joint it is directional relative to an axis rather than rotational and actually prevents any form of rotation.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`w_anchor_x` — The x coordinate where the joint is anchored, within the game world

`w_anchor_y` — The y coordinate where the joint is anchored, within the game world

`w_axis_x` — The x component of the axis vector

`w_axis_y` — The y component of the axis vector

`lower_trans_limit` — The lower permitted limit for the joint movement

`upper_trans_limit` — The lower permitted limit for the joint movement

`limit` — Whether to limit the movement of the joint (true) or not (false)

`max_motor_force` — Sets the maximum movement speed for the motor

`motor_speed` — This is the speed at which the motor should move

`motor` — Whether the motor should be active (true) or not (false)

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- У нас есть две иллюстративные точки объекта в якорной точке с осью движения, определяемой от вектора координат w_axis_x/w_axis_y относительно координат (0, 0) физики мира (так что х компонент 0 и y компонент 1 (0, 1) сделает сустав вертикальным призматическим суставом).
- При этом можно определить, что у сустава есть двигатель или нет.

[Карточка темы](../Темы/Physics.md#p-48a3f5823a45) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_prismatic_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_prismatic_create.htm)

## physics_joint_pulley_create

`physics_joint_pulley_create(inst1, inst2, w_anchor1_x, w_anchor1_y, w_anchor2_x, w_anchor2_y, l_anchor1_x, l_anchor1_y, l_anchor2_x, l_anchor2_y, ratio, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает движущееся соединение между двумя точками объекта физики. Щекоточное соединение используется для соединения двух объектов в мире физики таким образом, что перемещение одного будет непосредственно влиять на движение другого.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `w_anchor1_x` | `Real` | Обязательный | Х координируется где первая часть сустава крепится в игровом мире |
| `w_anchor1_y` | `Real` | Обязательный | У координируется где первая часть сустава крепится в мире игр |
| `w_anchor2_x` | `Real` | Обязательный | Х координирует, где вторая часть сустава крепится в игровом мире |
| `w_anchor2_y` | `Real` | Обязательный | У координируется, где вторая часть сустава крепится в игровом мире. |
| `l_anchor1_x` | `Id.Instance` | Обязательный | Местная х-координация, где сустав 1 крепится к первому объекту |
| `l_anchor1_y` | `Id.Instance` | Обязательный | Местная y координирует, где сустав 1 прикрепляется к первому объекту |
| `l_anchor2_x` | `Id.Instance` | Обязательный | Местная х-координация, где сустав 2 крепится ко второму объекту |
| `l_anchor2_y` | `Id.Instance` | Обязательный | Местная y координирует, где сустав 2 прикрепляется ко второму объекту |
| `ratio` | `Id.Instance` | Обязательный | Установить отношение скорости между двумя точками объекта |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_pulley_create(inst1, inst2, anchor_1_x, anchor_1_y, anchor_2_x, anchor_2_y, local_anchor_1_x, local_anchor_1_y, local_anchor_2_x, local_anchor_2_y, ratio, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a pulley joint between two physics instances. A pulley joint is used to connect two instances within the physics world in such a way that moving one will directly influence the movement of the other.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`w_anchor1_x` — The x coordinate where the first part of joint is anchored, within the game world

`w_anchor1_y` — The y coordinate where the first part of the joint is anchored, within the game world

`w_anchor2_x` — The x coordinate where the second part of the joint is anchored, within the game world

`w_anchor2_y` — The y coordinate where the second part of the joint is anchored, within the game world

`l_anchor1_x` — The local x coordinate where joint 1 is anchored to the first instance

`l_anchor1_y` — The local y coordinate where joint 1 is anchored to the first instance

`l_anchor2_x` — The local x coordinate where joint 2 is anchored to the second instance

`l_anchor2_y` — The local y coordinate where joint 2 is anchored to the second instance

`ratio` — Set the velocity ratio between two instances

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Движущееся соединение используется для соединения двух объектов в мире физики таким образом, что движение одного из них будет непосредственно влиять на движение другого.
- Если вы посмотрите на INst2 вы можете увидеть, что его местная точка якоря была сведена с 20 пикселей на "левую" из ее происхождения (Помните!
- Как и в случае со всеми суставами, если вы установите значение кола до true, то два случая объекта могут взаимодействовать и взаимодействовать друг с другом, но только в случае столкновения.

[Карточка темы](../Темы/Physics.md#p-0eb1a23066a7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_pulley_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_pulley_create.htm)

## physics_joint_revolute_create

`physics_joint_revolute_create(inst1, inst2, w_anchor_x, w_anchor_y, ang_min_limit, ang_max_limit, ang_limit, max_motor_torque, motor_speed, motor, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает революционное соединение между двумя точками физики. Револьтное соединение заставляет два тела разделить общую якорную точку (часто называемую точкой петель), и соединение имеет одну степень свободы - относительное вращение двух тел вокруг этой точки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `w_anchor_x` | `Real` | Обязательный | Х координаты для совместного, внутри игрового мира |
| `w_anchor_y` | `Real` | Обязательный | y координируется для общего, внутри игрового мира |
| `ang_min_limit` | `Real` | Обязательный | Нижний допустимый предел для угла сустава |
| `ang_max_limit` | `Real` | Обязательный | Верхний допустимый предел для угла сустава |
| `ang_limit` | `Bool` | Обязательный | Предельно ли ограничивать угол сустава (true) или нет (false) |
| `max_motor_torque` | `Real` | Обязательный | Устанавливает максимальный крутящий момент двигателя, используемый для достижения желаемой скорости движения (в Ньютонах на метр) |
| `motor_speed` | `Real` | Обязательный | Это скорость, с которой двигатель должен вращаться |
| `motor` | `Bool` | Обязательный | Должен ли двигатель быть активным (true) или нет (false) |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_revolute_create(inst1, inst2, anchor_x, anchor_y, lower_angle_limit, upper_angle_limit, enable_limit, max_motor_torque, motor_speed, enable_motor, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a revolute joint between two physics instances. A revolute joint forces two bodies to share a common anchor point (often called a hinge point) and the joint has a single degree of freedom - the relative rotation of the two bodies around this point.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`w_anchor_x` — The x coordinate for the joint, within the game world

`w_anchor_y` — The y coordinate for the joint, within the game world

`ang_min_limit` — The lower permitted limit for the joint angle

`ang_max_limit` — The upper permitted limit for the joint angle

`ang_limit` — Whether the to limit the angle of the joint (true) or not (false)

`max_motor_torque` — Sets the maximum motor torque used to achieve the desired motor speed (in Newtons per meter)

`motor_speed` — This is the speed at which the motor should rotate

`motor` — Whether the motor should be active (true) or not (false)

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Если вы посмотрите на изображение, то увидите, что два образца объекта были созданы для частичного совпадения и в точке, где они касаются, мы определили революционный сустав.
- Как вы видите, углы в мире физики не такие же, как углы GameMaker, где правая - 0 градусов, и затем они идут против часовой стрелки, так что вверх - 90, слева - 180, а вниз - 270.

[Карточка темы](../Темы/Physics.md#p-59a6c6d209ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_revolute_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_revolute_create.htm)

## physics_joint_rope_create

`physics_joint_rope_create(inst1, inst2, w_anchor1_x, w_anchor1_y, w_anchor2_x, w_anchor2_y, maxlength, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает канатный сустав между двумя точками физики. Вертикальный сустав - это тот, который используется для объединения двух образцов объекта, что вы хотите держать постоянное расстояние друг от друга, независимо от того, какие другие силы действуют на него.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `w_anchor1_x` | `Real` | Обязательный | Первая х координаты для сустава, внутри мира игр |
| `w_anchor1_y` | `Real` | Обязательный | Первая y координируется для общего, внутри игрового мира |
| `w_anchor2_x` | `Real` | Обязательный | Вторая х координаты для совместного, внутри игрового мира |
| `w_anchor2_y` | `Real` | Обязательный | вторая y координаты для сустава, в мире игр |
| `maxlength` | `Real` | Обязательный | Максимальная длина сустава может "растягиваться" |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_rope_create(inst1, inst2, anchor_1_x, anchor_1_y, anchor_2_x, anchor_2_y, maxLength, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a rope joint between two physics instances. A rope joint is one which is used to join two instances that you want to keep a constant distance apart, no matter what other forces are acting on it.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`w_anchor1_x` — The first x coordinate for the joint, within the game world

`w_anchor1_y` — The first y coordinate for the joint, within the game world

`w_anchor2_x` — The second x coordinate for the joint, within the game world

`w_anchor2_y` — the second y coordinate for the joint, within the game world

`maxlength` — The maximum length that the joint can "stretch"

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Как вы видите, якорные точки указаны как координаты комнаты, поэтому при их определении необходимо проявлять осторожность, особенно в том случае, если объект создается одновременно с суставами, а не помещается в комнату через Room Editor.

[Карточка темы](../Темы/Physics.md#p-3174e309e72a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_rope_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_rope_create.htm)

## physics_joint_set_value

`physics_joint_set_value(joint, field, value)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет значение совместного имущества, соответствующего данной константе сустава данного значения.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `joint` | `Id.PhysicsJoint` | Обязательный | Индекс сустава, который вы хотите изменить |
| `field` | `Constant.PhysicsJointProperty` | Обязательный | Постоянность совместного имущества, которое вы хотите изменить |
| `value` | `Any` | Обязательный | Новая стоимость совместного имущества |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the value of the joint property corresponding to the given joint constant to the given value.

`joint` — The index of the joint that you wish to change

`field` — The constant for the joint property that you wish to change

`value` — The new value for the joint property

</details>

**Особенности применения**

- Некоторые свойства суставов могут быть изменены и установлены даже после создания сустава.

[Карточка темы](../Темы/Physics.md#p-446ef31111b0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_set_value.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_set_value.htm)

## physics_joint_weld_create

`physics_joint_weld_create(inst1, inst2, anchor_x, anchor_y, ref_angle, freq_hz, damping_ratio, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает сварное соединение между двумя точками физики. Сварное соединение предназначено для того, чтобы прикреплять две арматуры в прочной, но гибкой связке и обеспечивать гибкость между двумя сцепленными приспособлениями, но без растяжения, связанного, например, с дистанционным суставом, и всегда будет пытаться "растормозить" к исходному углу, когда они помещены под любое напряжение или нагрузку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `anchor_x` | `Real` | Обязательный | Х координаты для совместного, внутри игрового мира |
| `anchor_y` | `Real` | Обязательный | y координируется для общего, внутри игрового мира |
| `ref_angle` | `Real` | Обязательный | Угол соединения, который следует поддерживать |
| `freq_hz` | `Real` | Обязательный | Это частота осцилляции сустава в герце. |
| `damping_ratio` | `Real` | Обязательный | Это демпферное отношение для сустава |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_weld_create(inst1, inst2, anchor_x, anchor_y, ref_angle, freq_hz, damping_ratio, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a weld joint between two physics instances. The weld joint is designed to attach two fixtures together in a strong, yet flexible bond and will permit flexing between the two joined fixtures but without the stretching associated with, for example, a distance joint, and will always try to "spring" back to the reference angle when put under any stress or load.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`anchor_x` — The x coordinate for the joint, within the game world

`anchor_y` — The y coordinate for the joint, within the game world

`ref_angle` — The joint angle to maintain

`freq_hz` — This is the oscillation frequency for the joint, in hertz

`damping_ratio` — This damping ratio for the joint

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Сварной сустав предназначен для крепления двух крепежных деталей в прочной, но гибкой связке.
- Вы определяете точку в комнате, где должно быть создано сустав, а также угол, который вы хотите, чтобы сустав пытался и поддерживался в любое время, как показано на рисунке ниже:
- Как вы видите, якорные точки указаны как координаты комнаты, поэтому при их определении необходимо проявлять осторожность, особенно если объект создается одновременно с суставами, а не помещается в комнату через Room Editor.

[Карточка темы](../Темы/Physics.md#p-ec4512b7f1e4) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_weld_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_weld_create.htm)

## physics_joint_wheel_create

`physics_joint_wheel_create(inst1, inst2, anchor_x, anchor_y, axis_x, axis_y, enablemotor, max_motor_torque, motor_speed, freq_hz, damping_ratio, col)` → `Id.PhysicsJoint`

**Статус** — Pure=`false`.

Эта функция создает колесный сустав между двумя примерами физики. Колесный сустав сочетает поршнь и револьтный сустав, как колесо, установленное на ударопоглощающем устройстве автомобиля.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `inst1` | `Id.Instance` | Обязательный | Первый случай соединения объекта с суставом |
| `inst2` | `Id.Instance` | Обязательный | Второй объект для подключения к суставу |
| `anchor_x` | `Real` | Обязательный | Х координирует место, где сустав крепится, в мире игр |
| `anchor_y` | `Real` | Обязательный | У координируется, где сустав крепится, в мире игр |
| `axis_x` | `Real` | Обязательный | x элемент вектора оси колеса |
| `axis_y` | `Real` | Обязательный | Элемент y вектора оси колеса |
| `enablemotor` | `Bool` | Обязательный | Должен ли двигатель быть активным (true) или нет (false) |
| `max_motor_torque` | `Real` | Обязательный | Устанавливает максимальный крутящий момент двигателя, используемый для достижения желаемой скорости движения (в Ньютонах на метр) |
| `motor_speed` | `Real` | Обязательный | Это скорость, с которой двигатель должен вращаться |
| `freq_hz` | `Real` | Обязательный | Это частота осцилляции сустава в герце. |
| `damping_ratio` | `Real` | Обязательный | Это демпферное отношение для сустава |
| `col` | `Bool` | Обязательный | Могут ли два объектных образца коллизировать (true) или нет (false) |

Подсказка имён компилятора — `physics_joint_wheel_create(inst1, inst2, anchor_x, anchor_y, axis_x, axis_y, enableMotor, max_motor_torque, motor_speed, freq_hz, damping_ratio, collideInstances)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a wheel joint between two physics instances. A wheel joint combines a piston and a revolute joint, like a wheel mounted on the shock absorber of a car.

`inst1` — The first instance to connect with the joint

`inst2` — The second instance to connect with the joint

`anchor_x` — The x coordinate where the joint is anchored, within the game world

`anchor_y` — The y coordinate where the joint is anchored, within the game world

`axis_x` — The x component of the wheel axis vector

`axis_y` — The y component of the wheel axis vector

`enablemotor` — Whether the motor should be active (true) or not (false)

`max_motor_torque` — Sets the maximum motor torque used to achieve the desired motor speed (in Newtons per meter)

`motor_speed` — This is the speed at which the motor should rotate

`freq_hz` — This is the oscillation frequency for the joint, in hertz

`damping_ratio` — This damping ratio for the joint

`col` — Whether the two instances can collide (true) or not (false)

</details>

**Особенности применения**

- Колесный шарнир просто сочетает поршнь и регулирующий сустав, как колесо, установленное на ударопоглощающем устройстве автомобиля.
- Если вы предпочитаете использовать двигатель, то второй объект вращается вокруг положения якоря и вы можете установить максимальный крутящий момент двигателя, используемый для достижения желаемой скорости движения двигателя (Н/м), а также скорость, при которой двигатель должен поворачиваться.
- Как и в случае со всеми суставами, если вы установите значение кола до true, то два случая объекта могут взаимодействовать и взаимодействовать друг с другом, но только в случае столкновения.

[Карточка темы](../Темы/Physics.md#p-a99f46325359) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_wheel_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Joints/physics_joint_wheel_create.htm)

## physics_mass_properties

`physics_mass_properties(mass, local_center_x, local_center_y, inertia)` → `Undefined`

**Статус** — Pure=`false`.

Функция служит для установления значений запатентованной массы и инерции для случая объекта с физикой. Обратите внимание, что масса рассчитывается в реальном мире (т.е.: килограммы) и вы должны всегда пытаться сохранять значения реалистичными для того, что вы моделируете.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `mass` | `Real` | Обязательный | Новая масса, которую вы хотите получить. |
| `local_center_x` | `Real` | Обязательный | Местная координата х нового центра массы. |
| `local_center_y` | `Real` | Обязательный | Местная y координирует новый центр массы. |
| `inertia` | `Real` | Обязательный | Установите инерцию для крепления. |

Подсказка имён компилятора — `physics_mass_properties(mass, local_centre_of_mass_x, local_centre_of_mass_y, inertia)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to set custom mass and inertia values for a physics-enabled instance. Note that the mass is calculated in real world weight (i.e.:kilograms) and you should always try and keep values realistic for what you are modelling.

`mass` — The new mass that you want the fixture to have.

`local_center_x` — The local x coordinate of the new center of mass.

`local_center_y` — The local y coordinate of the new center of mass.

`inertia` — Set the inertia for the fixture.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Эта функция не устанавливает массу и инерцию для индивидуальных крепежных деталей, а скорее для всей физики, допускаемой для объекта, независимо от того, сколько крепежной арматуры связано с ним.
- ПРИМЕЧАНИЕ Эта функция должна использоваться только в случае необходимости, поскольку физико-моделирование предназначено для обеспечения оптимального значения массы и инерции с учетом плотности и размера фиксирующего приспособления.
- Масса рассчитывается в реальном мире (т.е. в килограммах), поэтому всегда нужно стараться сохранять реалистичные значения для того, что вы моделируете.
- Центр массы рассчитывается для вас автоматически на основе формы зажимного приспособления (или зажимных приспособлений), который вы определили.
- Однако это может быть неверно или вы можете искать конкретный эффект от вашего физики объекта, в этом случае эта функция также может быть использована для изменения координат x и y для центра массы.

[Карточка темы](../Темы/Physics.md#p-2308d278dc90) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_mass_properties.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_mass_properties.htm)

## physics_particle_count

`physics_particle_count()` → `Real`

**Статус** — Pure=`true`.

Эта функция повторит количество частиц, которые активны в комнате с физикой.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the number of particles that are active in a physics-enabled room.

</details>

[Карточка темы](../Темы/Physics.md#p-ab17a52c8977) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_count.htm)

## physics_particle_create

`physics_particle_create(flags, x, y, xv, yv, col, alpha, category)` → `Id.PhysicsParticle`

**Статус** — Pure=`false`.

С помощью функции можно создать одну частицу где угодно в вашей комнате игры, установив определенные флаги и свойства.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flags` | `Constant.PhysicsParticleFlag` | Обязательный | Флаги, которые должны быть на частице. |
| `x` | `Real` | Обязательный | Положение x для создания частицы в. |
| `y` | `Real` | Обязательный | Положение y для создания частицы в. |
| `xv` | `Real` | Обязательный | Начальная горизонтальная скорость. |
| `yv` | `Real` | Обязательный | Начальная вертикальная скорость. |
| `col` | `Constant.Color` | Обязательный | Базовый цвет, используемый для частицы. |
| `alpha` | `Real` | Обязательный | Основание альфа для частицы. |
| `category` | `Real` | Обязательный | Категория, к которой относится частица, определенная пользователем. |

Подсказка имён компилятора — `physics_particle_create(typeflags, x, y, xv, yv, col, alpha, category)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a single particle anywhere within your game room, setting certain flags and properties.

`flags` — The flags to set on the particle.

`x` — The x position to create the particle at.

`y` — The y position to create the particle at.

`xv` — The initial horizontal velocity.

`yv` — The initial vertical velocity.

`col` — The base colour to use for the particle.

`alpha` — The base alpha to use for the particle.

`category` — The user-defined category to which the particle belongs.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Вы можете использовать любое целое значение для категории, за исключением 0, которое зарезервировано с помощью моделирования и используется для выбора всех категорий других функций (как для чертежей).
- Эти флаги используют бит-мазки для создания конечного выходного значения, которое затем проверяется для определения различных основных свойств частиц (при этом исходное значение всегда составляет phy_particle_flag_water).
- Кроме флагов, вы можете также установить положение в комнате для создания частицы при первоначальной горизонтальной и вертикальной скорости, первоначальном цвете и альфа, а также категории пользователя.

[Карточка темы](../Темы/Physics.md#p-ada0d2725ecd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_create.htm)

## physics_particle_delete

`physics_particle_delete(ind)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить (отключить) частицу из физики в текущем зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Id.PhysicsParticle` | Обязательный | Указатель (ID) частиц, подлежащий исключению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete (remove) a particle from the physics simulation in the current room.

`ind` — The index (ID) of the particle to delete.

</details>

[Карточка темы](../Темы/Physics.md#p-d851bd609edd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete.htm)

## physics_particle_delete_region_box

`physics_particle_delete_region_box(x, y, halfwidth, halfheight)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить (отключить) все частицы, которые входят в пределы определенной прямоугольной области из физики в текущем зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение х центра зоны исключить. |
| `y` | `Real` | Обязательный | У положение центра зоны исключить. |
| `halfwidth` | `Real` | Обязательный | Полуширина прямоугольника. |
| `halfheight` | `Real` | Обязательный | Полувысока прямоугольника. |

Подсказка имён компилятора — `physics_particle_delete_region_box(x, y, halfWidth, halfHeight)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete (remove) all the particles that fall within the bounds of the defined rectangular area from the physics simulation in the current room.

`x` — The x position of the center of the area to delete.

`y` — The y position of the center of the area to delete.

`halfwidth` — The half width of the rectangle.

`halfheight` — The half height of the rectangle.

</details>

[Карточка темы](../Темы/Physics.md#p-9c4bc442c2ab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_box.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_box.htm)

## physics_particle_delete_region_circle

`physics_particle_delete_region_circle(x, y, radius)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить (отключить) все частицы, которые входят в пределы определенной круговой области из физики моделирования в данном зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение х центра зоны исключить. |
| `y` | `Real` | Обязательный | У положение центра зоны исключить. |
| `radius` | `Real` | Обязательный | Радиус (в пикселях) окружности: исключить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete (remove) all the particles that fall within the bounds of the defined circular area from the physics simulation in the current room.

`x` — The x position of the center of the area to delete.

`y` — The y position of the center of the area to delete.

`radius` — The radius (in pixels) of the circular area to delete.

</details>

[Карточка темы](../Темы/Physics.md#p-8cd23f8087fa) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_circle.htm)

## physics_particle_delete_region_poly

`physics_particle_delete_region_poly(pointlist)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить (отключить) все частицы, которые входят в пределы определенной многоугольной области из физики симулирования в данном зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `pointlist` | `Id.DsList` | Обязательный | Список точек для создания многоугольника. |

Подсказка имён компилятора — `physics_particle_delete_region_poly(pointList)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete (remove) all the particles that fall within the bounds of the defined polygonal area from the physics simulation in the current room.

`pointlist` — A DS list of points to use to create the polygon.

</details>

**Особенности применения**

- Следует иметь в виду, что в определении многоугольника должно быть не менее трех точек и не более восьми.

[Карточка темы](../Темы/Physics.md#p-fad080ed9255) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_poly.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_delete_region_poly.htm)

## physics_particle_draw

`physics_particle_draw(typemask, category, sprite, subimg)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет нарисовать изображение в положении всех частиц, которые имеют одну и ту же категорию, определенную пользователем, и имеют флаги, которые совпадают с теми, которые установлены для маски. Значение маски определяется таким же образом, как вы определяете флаги при создании частицы, т.е. с помощью битусов или &amp;quot; Δ &amp;quot; для маскировки соответствующих бит для каждого флага.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `typemask` | `Real` | Обязательный | Маска, чтобы сравнить флаги частиц. |
| `category` | `Real` | Обязательный | Нарисовать определенную для пользователя категорию (использовать 0 для рисования всех категорий). |
| `sprite` | `Asset.GMSprite` | Обязательный | Изображение, используемое для каждой частицы. |
| `subimg` | `Real` | Обязательный | image_index рисунка для рисования. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw a sprite at the position of all the particles that share the same user-defined category value, and that have flags which coincide with those set for the mask. The mask value is defined in the same way as you would define the flags when creating the particle, i.e.: using the bitwise or "&#124;" to mask off the appropriate bits for each flag.

`typemask` — The mask to compare the particles flags with.

`category` — The user-defined category to draw (use 0 to draw all categories).

`sprite` — The sprite to use for each particle.

`subimg` — The image_index of the sprite to draw.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция будет нарисовать все частицы в моделировании физики с флагами, которые совпадают с флагами маски, независимо от того, являются ли они отдельными частицами или группами, если категория пользователя одинакова.
- При создании частицы используются цвет и альфа-измерения, и она вращается с угловым импульсом частицы.

[Карточка темы](../Темы/Physics.md#p-093ed2366416) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw.htm)

## physics_particle_draw_ext

`physics_particle_draw_ext(typemask, category, sprite, subimg, xscale, yscale, ang, col, alpha)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет нарисовать изображение в положении всех частиц, которые имеют одну и ту же категорию, определенную пользователем, и имеют флаги, которые совпадают с теми, которые установлены для маски. Значение маски определяется таким же образом, как вы определяете флаги при создании частиц, т.е. используя биту по стрелке или &amp;quot; Δ &amp;quot; для маскировки соответствующих бит для каждого флага.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `typemask` | `Real` | Обязательный | Маска, чтобы сравнить флаги частиц. |
| `category` | `Real` | Обязательный | Нарисовать определенную для пользователя категорию (использовать 0 для рисования всех категорий). |
| `sprite` | `Asset.GMSprite` | Обязательный | Изображение, используемое для каждой частицы. |
| `subimg` | `Real` | Обязательный | image_index рисунка для рисования. |
| `xscale` | `Real` | Обязательный | Коэффициент шкалы, применяемый к спрайте изображения вдоль оси х. |
| `yscale` | `Real` | Обязательный | Коэффициент шкалы, применяемый к спрайтному изображению вдоль оси y. |
| `ang` | `Real` | Обязательный | Угол (в градусах) для рисования спрайта. |
| `col` | `Constant.Color` | Обязательный | Цвет для смешивания с изображением спрайта (по умолчанию c_white). |
| `alpha` | `Real` | Обязательный | Значение альфа, которое следует использовать при рисунке (0-1). |

Подсказка имён компилятора — `physics_particle_draw_ext(typemask, category, sprite, subimg, xscale, yscale, angle, col, alpha)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw a sprite at the position of all the particles that share the same user-defined category value, and that have flags which coincide with those set for the mask. The mask value is defined in the same way as you would define the flags when creating the particles, i.e.: using the bitwise or "&#124;" to mask off the appropriate bits for each flag.

`typemask` — The mask to compare the particles flags with.

`category` — The user-defined category to draw (use 0 to draw all categories).

`sprite` — The sprite to use for each particle.

`subimg` — The image_index of the sprite to draw.

`xscale` — The scale factor to apply to the sprite along the x axis.

`yscale` — The scale factor to apply to the sprite along the y axis.

`ang` — The angle (in degrees) to draw the sprite at.

`col` — The colour to blend with the sprite (default is c_white).

`alpha` — The alpha value to use when drawing (0 - 1).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Эта функция будет нарисовать все частицы в моделировании физики с флагами, которые совпадают с флагами маски, независимо от того, являются ли они отдельными частицами или группами, если категория пользователя одинакова.
- При создании частицы будут игнорироваться цвет и альфа-значения, а вместо этого будут нарисованы с использованием шкалы, угла, цвета и альфа-показателей, указанных в этой функции.

[Карточка темы](../Темы/Physics.md#p-491554365f4f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw_ext.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_draw_ext.htm)

## physics_particle_get_damping

`physics_particle_get_damping()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно выяснить, что представляет собой текущее линейное демпинг для частиц в физико-моделировании (вы можете установить это значение с помощью physics_particle_set_damping()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out what the current linear damping is for particles in the physics simulation (you can set this value using physics_particle_set_damping()).

</details>

[Карточка темы](../Темы/Physics.md#p-dea72342bb63) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_damping.htm)

## physics_particle_get_data

`physics_particle_get_data(buffer, flags)` → `Id.Buffer`

**Статус** — Pure=`true`.

Эта функция возвращает различные элементы информации о каждой частице в физике с помощью установленных флагов. Используемый буфер должен был быть создан ранее с использованием функции buffer_create(), и должен быть типа «растения», причем размер должен быть приблизительно таким же, как и ожидаемый возврат данных.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `buffer` | `Id.Buffer` | Обязательный | (ранее созданный) буфер для хранения данных. |
| `flags` | `Real` | Обязательный | Флаги, используемые для извлечения данных о конкретных типах частиц. |

Подсказка имён компилятора — `physics_particle_get_data(buffer, dataFlags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns various pieces of information about each particle in the physics simulation using the given flags checked. The buffer used must have been created previously using the function buffer_create(), and should be of the "grow" type, with the size being approximately that of the expected return data.

`buffer` — The (previously created) buffer to use to store the data.

`flags` — The flags to use to extract data about specific particle types.

</details>

**Особенности применения**

- Используемый буфер должен был быть создан ранее с использованием функции buffer_create и должен быть типа &amp;quot; grow &amp;quot; , причем размер должен приблизительно соответствовать величине ожидаемых данных о возвращении.

[Карточка темы](../Темы/Physics.md#p-d59068345dc0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data.htm)

## physics_particle_get_data_particle

`physics_particle_get_data_particle(ind, buffer, flags)` → `Id.Buffer`

**Статус** — Pure=`true`.

Эта функция возвращает различные элементы информации об одной частице в физике с помощью выбранных флагов. Индекс частиц (его идентификатор) - это то, что было возвращено функцией physics_particle_create(), и используемый буфер должен был быть создан ранее с использованием функции buffer_create().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Real` | Обязательный | Индекс (ID) частицы для получения данных. |
| `buffer` | `Id.Buffer` | Обязательный | (ранее созданный) буфер для хранения данных. |
| `flags` | `Real` | Обязательный | Флаги, используемые для извлечения данных о конкретных типах частиц. |

Подсказка имён компилятора — `physics_particle_get_data_particle(ind, buffer, dataFlags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns various pieces of information about a single particle in the physics simulation using the given flags checked. The particle index (its ID) is that which was returned by the function physics_particle_create(), and the buffer used must have been created previously using the function buffer_create(). The buffer should be of the "grow" type, with the size being approximately that of the expected return data.

`ind` — The index (ID) of the particle to get the data from.

`buffer` — The (previously created) buffer to use to store the data.

`flags` — The flags to use to extract data about specific particle types.

</details>

**Особенности применения**

- Индекс частиц (его ID) представляет собой индекс, который был возвращен функцией physics_particle_create, и используемый буфер должен был быть создан ранее с использованием функции buffer_create.

[Карточка темы](../Темы/Physics.md#p-a971e890dda6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data_particle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_data_particle.htm)

## physics_particle_get_density

`physics_particle_get_density()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно выяснить, какая плотность течений для частиц в физике имитации (вы можете установить это значение с помощью physics_particle_set_density()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out what the current density is for particles in the physics simulation (you can set this value using physics_particle_set_density()).

</details>

[Карточка темы](../Темы/Physics.md#p-e6fe6ecd33cd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_density.htm)

## physics_particle_get_gravity_scale

`physics_particle_get_gravity_scale()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно выяснить, какой коэффициент гравитации представляет собой для частиц в физике (вы можете установить это значение с помощью physics_particle_set_gravity_scale()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out what the current gravity scale factor is for particles in the physics simulation (you can set this value using physics_particle_set_gravity_scale()).

</details>

[Карточка темы](../Темы/Physics.md#p-368f367e5f88) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_gravity_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_gravity_scale.htm)

## physics_particle_get_group_flags

`physics_particle_get_group_flags(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить флаги группы для группы частиц. Групповое значение - это то, что было возвращено, когда вы создали группу частиц с помощью функции physics_particle_group_end(), и функция возвращает значение, которое является совокупным значением текущего флага.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Real` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the group flags for a group of particles. The group value is that which was returned when you created the group of particles using the function physics_particle_group_end(), and the function will return a value which is the combined value of the currently set flags.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-30025497a749) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_group_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_group_flags.htm)

## physics_particle_get_max_count

`physics_particle_get_max_count()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно выяснить, что представляет собой текущее значение цоколя на частицах, разрешенных в физико-моделировании (вы можете установить это значение с помощью physics_particle_set_max_count()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out what the current cap value is on particles permitted in the physics simulation (you can set this value using physics_particle_set_max_count()).

</details>

[Карточка темы](../Темы/Physics.md#p-60286c5473cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_max_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_max_count.htm)

## physics_particle_get_radius

`physics_particle_get_radius()` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно выяснить, какой радиус (в пикселях) находится для частиц в физике (вы можете установить это значение с помощью physics_particle_set_radius()).

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can find out what the current radius (in pixels) is for particles in the physics simulation (you can set this value using physics_particle_set_radius()).

</details>

[Карточка темы](../Темы/Physics.md#p-513ffef26532) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_radius.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_get_radius.htm)

## physics_particle_group_add_point

`physics_particle_group_add_point(x, y)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает точку в комнате для определения формы многоугольника, который будет использоваться для создания группы мягких частиц тела. Вы должны были предварительно сигнализировать GameMaker, что вы собираетесь определить форму многоугольника с помощью функции physics_particle_group_polygon(), а затем использовать эту функцию для определения отдельных точек многоугольника.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `x` | `Real` | Обязательный | Положение x в комнате для точки. |
| `y` | `Real` | Обязательный | У в комнате для точки. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets a point in the room to define the shape of a polygon which will be used to create a group of soft body particles. You must have previously signaled to GameMaker that you are going define a polygon shape using the function physics_particle_group_polygon() and then use this function to define the individual points of the polygon.

`x` — The x position in the room for the point.

`y` — The y position in the room for the point.

</details>

[Карточка темы](../Темы/Physics.md#p-9bd1c260224f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_add_point.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_add_point.htm)

## physics_particle_group_begin

`physics_particle_group_begin(flags, groupflags, x, y, ang, xv, yv, ang_velocity, col, alpha, strength, category)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно создать группу частиц в комнате.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flags` | `Constant.PhysicsParticleFlag` | Обязательный | Флаги, которые должны быть на частице. |
| `groupflags` | `Constant.PhysicsParticleGroupFlag` | Обязательный | Группа флагов, чтобы установить на частицу. |
| `x` | `Real` | Обязательный | Положение x для создания группы частиц в. |
| `y` | `Real` | Обязательный | Положение y для создания группы частиц в. |
| `ang` | `Real` | Обязательный | Угол (в градусах) для поворота группы на созидательный. |
| `xv` | `Real` | Обязательный | Начальная горизонтальная скорость. |
| `yv` | `Real` | Обязательный | Начальная вертикальная скорость. |
| `ang_velocity` | `Real` | Обязательный | Начальная угловая скорость. |
| `col` | `Constant.Color` | Обязательный | Исходный цвет, используемый для группы частиц. |
| `alpha` | `Real` | Обязательный | Основание альфа для группы частиц. |
| `strength` | `Real` | Обязательный | Установите прочность на связующее звено между частицами в группе. |
| `category` | `Real` | Обязательный | Категория, к которой относится группа, определенная пользователем. |

Подсказка имён компилятора — `physics_particle_group_begin(typeflags, groupflags, x, y, ang, xv, yv, angVelocity, col, alpha, strength, category)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can create a group of particles in a room.

`flags` — The flags to set on the particle.

`groupflags` — The group flags to set on the particle.

`x` — The x position to create the particle group at.

`y` — The y position to create the particle group at.

`ang` — The angle (in degrees) to rotate the group to on create.

`xv` — The initial horizontal velocity.

`yv` — The initial vertical velocity.

`ang_velocity` — The initial angular velocity.

`col` — The base colour to use for the particle group.

`alpha` — The base alpha to use for the particle group.

`strength` — Set the cohesion strength between particles in the group.

`category` — The user-defined category to which the group belongs.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Для категории можно использовать любое целое значение, за исключением 0, которое зарезервировано для моделирования и используется для выбора всех категорий других функций (как для чертежей).
- ПРИМЕЧАНИЕ: На соединении группы частиц будут также влиять флаги типа частиц, которые вы установили, и если вы пометите частицы как частицы водного типа (например), то когда группа соприкасается с другой арматурой, она разрушится, а если вы пометите частицу как весенний тип, то она сохранит свою сплоченность при столкновении.
- Эти флаги групп используют бит-сматривание для создания конечного значения вывода, которое затем проверяется для определения различных основных свойств группы, за исключением тех, которые устанавливаются флагами частиц.
- Кроме флагов, вы можете также установить положение в комнате для создания группы частиц в (положение будет центром массы готовой группы), первоначальной горизонтальной и вертикальной скорости, а также угловой скорости группы, что позволит создать движущиеся, вращающиеся группы.
- Вы также можете установить первоначальный цвет и альфа всех частиц в группе, причем значения используются при рисовании частиц с использованием функции physics_particle_draw().

[Карточка темы](../Темы/Physics.md#p-40edcd95f835) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_begin.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_begin.htm)

## physics_particle_group_box

`physics_particle_group_box(halfwidth, halfheight)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет форму группы частиц, создаваемой в форме коробки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `halfwidth` | `Real` | Обязательный | Полушире коробки. |
| `halfheight` | `Real` | Обязательный | Полувысока коробки. |

Подсказка имён компилятора — `physics_particle_group_box(halfWidth, halfHeight)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the shape of the particle group that is being created to a box shape.

`halfwidth` — The half width of the box.

`halfheight` — The half height of the box.

</details>

[Карточка темы](../Темы/Physics.md#p-3f4d32afe136) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_box.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_box.htm)

## physics_particle_group_circle

`physics_particle_group_circle(radius)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет форму группы частиц, создаваемой в форме окружности.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `radius` | `Real` | Обязательный | Радиус (в пикселях) окружности, чтобы создать. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the shape of the particle group that is being created to a circle shape.

`radius` — The radius (in pixels) of the circle to create.

</details>

[Карточка темы](../Темы/Physics.md#p-146dad73861a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_circle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_circle.htm)

## physics_particle_group_count

`physics_particle_group_count(group)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает количество частиц, которые активны в одной группе.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Real` | Обязательный | Отсчет группового индекса (ID) группы частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the number of particles that are active in a single group.

`group` — The group index (ID) of the particle group to count.

</details>

[Карточка темы](../Темы/Physics.md#p-0da236d4e894) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_count.htm)

## physics_particle_group_delete

`physics_particle_group_delete(ind)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно удалить (отключить) группу частиц из физики в текущем зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `ind` | `Real` | Обязательный | Индекс (ID) группы частиц, подлежащий исключению. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can delete (remove) a particle group from the physics simulation in the current room.

`ind` — The index (ID) of the particle group to delete.

</details>

[Карточка темы](../Темы/Physics.md#p-a491efc1f676) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_delete.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_delete.htm)

## physics_particle_group_end

`physics_particle_group_end()` → `Id.PhysicsParticleGroup`

**Статус** — Pure=`false`.

Эта функция используется для завершения определения формы группы частиц.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to end the definition of a particle group shape.

</details>

[Карточка темы](../Темы/Physics.md#p-66bef840ca01) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_end.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_end.htm)

## physics_particle_group_get_ang_vel

`physics_particle_group_get_ang_vel(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить угловую скорость группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the angular velocity of a group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-b949b680200b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_ang_vel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_ang_vel.htm)

## physics_particle_group_get_angle

`physics_particle_group_get_angle(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить вращение (вращение) в комнате группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the rotation (angle) in the room of a group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-f2b786badeab) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_angle.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_angle.htm)

## physics_particle_group_get_centre_x

`physics_particle_group_get_centre_x(group)` → `Real`

**Статус** — Pure=`true`.

С этой функцией можно извлечь x компонент центра массы целой группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the x component of the center of mass of an entire group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-8b145f0341dd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_x.htm)

## physics_particle_group_get_centre_y

`physics_particle_group_get_centre_y(group)` → `Real`

**Статус** — Pure=`true`.

С этой функцией можно извлечь y компонент центра массы целой группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the y component of the center of mass of an entire group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-f7fc60de9b9f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_centre_y.htm)

## physics_particle_group_get_data

`physics_particle_group_get_data(group, buffer, flags)` → `Id.Buffer`

**Статус** — Pure=`true`.

Эта функция возвращает различные элементы информации о группе частиц в физике с помощью проверяемых флагов.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Для получения данных по групповому индексу (ID) группы частиц. |
| `buffer` | `Id.Buffer` | Обязательный | (ранее созданный) буфер для хранения данных. |
| `flags` | `Real` | Обязательный | Флаги, используемые для извлечения данных о конкретных типах частиц. |

Подсказка имён компилятора — `physics_particle_group_get_data(group, buffer, dataFlags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns various pieces of information about a group of particles in the physics simulation using the given flags checked.

`group` — The group index (ID) of the particle group to get the data from.

`buffer` — The (previously created) buffer to use to store the data.

`flags` — The flags to use to extract data about specific particle types.

</details>

[Карточка темы](../Темы/Physics.md#p-576c7b218be6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_data.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_data.htm)

## physics_particle_group_get_inertia

`physics_particle_group_get_inertia(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить инерцию целой группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the inertia of an entire group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-91da03cb0373) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_inertia.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_inertia.htm)

## physics_particle_group_get_mass

`physics_particle_group_get_mass(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить массу целой группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the mass of an entire group of particles.

</details>

[Карточка темы](../Темы/Physics.md#p-d23c440e36af) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_mass.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_mass.htm)

## physics_particle_group_get_vel_x

`physics_particle_group_get_vel_x(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить горизонтальную скорость группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the horizontal velocity of a group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-90b522cb0ba6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_x.htm)

## physics_particle_group_get_vel_y

`physics_particle_group_get_vel_y(group)` → `Real`

**Статус** — Pure=`true`.

С этой функцией можно получить вертикальную скорость группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the vertical velocity of a group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-16621acecccd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_vel_y.htm)

## physics_particle_group_get_x

`physics_particle_group_get_x(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить положение x в комнате группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the x position in the room of a group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-e2ee04bfada0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_x.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_x.htm)

## physics_particle_group_get_y

`physics_particle_group_get_y(group)` → `Real`

**Статус** — Pure=`true`.

С помощью функции можно получить положение y в комнате группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Id.PhysicsParticleGroup` | Обязательный | Группа частиц, которую нужно получить. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can retrieve the y position in the room of a group of particles.

`group` — The particle group to get.

</details>

[Карточка темы](../Темы/Physics.md#p-1100c912bf8c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_y.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_get_y.htm)

## physics_particle_group_join

`physics_particle_group_join(to, from)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно объединить две группы частиц вместе, и объединённые группы будут вести себя так, как будто они оба являются частью одного существа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `to` | `Id.PhysicsParticleGroup` | Обязательный | Первая группа частиц, которая присоединится. |
| `from` | `Id.PhysicsParticleGroup` | Обязательный | Вторая группа частиц, которая присоединится. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can join two particle groups together, and the joined groups will then behave as if they were both part of a single entity.

`to` — The first particle group to join.

`from` — The second particle group to join.

</details>

[Карточка темы](../Темы/Physics.md#p-c8c5e6e252b1) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_join.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_join.htm)

## physics_particle_group_polygon

`physics_particle_group_polygon()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет форму группы частиц, создаваемой в виде многоугольника.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the shape of the particle group that is being created to a polygon shape.

</details>

**Особенности применения**

- Затем вы определите точки многоугольника, зовущие функцию physics_particle_group_add_point(), установив положение x/y в комнате для каждой (минимум 3, максимум 8, и они могут быть определены как конклавы, но точки внутри формы будут игнорироваться).

[Карточка темы](../Темы/Physics.md#p-1691f8f7050c) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_polygon.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_group_polygon.htm)

## physics_particle_set_category_flags

`physics_particle_set_category_flags(category, flags)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно изменить флаги частиц для категории частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `category` | `Real` | Обязательный | Категория частиц, которую нужно установить. |
| `flags` | `Real` | Обязательный | Флаги, которые должны быть на частице. |

Подсказка имён компилятора — `physics_particle_set_category_flags(category, typeflags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the particle flags for a category of particles.

`category` — The particle category to set.

`flags` — The flags to set on the particle.

</details>

**Особенности применения**

- Эти флаги используют бит-маскировку для создания конечного выходного значения, которое затем проверяется для определения различных основных свойств категории частиц (при этом исходное значение всегда составляет phy_particle_flag_water).

[Карточка темы](../Темы/Physics.md#p-f4e0e47b6a15) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_category_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_category_flags.htm)

## physics_particle_set_damping

`physics_particle_set_damping(damping)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно установить линейное демпинг частиц в моделировании.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `damping` | `Real` | Обязательный | Линейное демпфирование, применяемое к арматуре для твердых частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the linear damping of particles in the simulation.

`damping` — The linear damping to be applied to the particle fixture.

</details>

[Карточка темы](../Темы/Physics.md#p-a5124bf7501d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_damping.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_damping.htm)

## physics_particle_set_density

`physics_particle_set_density(density)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить плотность частиц в физике.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `density` | `Real` | Обязательный | Плотность крепления частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the density of the particles in a physics simulation.

`density` — The density of the particle fixture.

</details>

[Карточка темы](../Темы/Physics.md#p-948a6f8a3b41) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_density.htm)

## physics_particle_set_flags

`physics_particle_set_flags(index, flags)` → `Real`

**Статус** — Pure=`false`.

С этой функцией можно изменить флаги частиц для отдельной частицы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Real` | Обязательный | Индекс частицы. |
| `flags` | `Real` | Обязательный | Флаги, которые должны быть на частице. |

Подсказка имён компилятора — `physics_particle_set_flags(ind, typeflags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the particle flags for an individual particle.

`index` — The index of the particle.

`flags` — The flags to set on the particle.

</details>

**Особенности применения**

- Эти флаги используют бит-мазки для создания конечного выходного значения, которое затем проверяется для определения различных основных свойств частиц (при этом исходное значение всегда составляет phy_particle_flag_water).

[Карточка темы](../Темы/Physics.md#p-30b93040442b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_flags.htm)

## physics_particle_set_gravity_scale

`physics_particle_set_gravity_scale(scale)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией можно установить коэффициент гравитации частиц в физике.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `scale` | `Real` | Обязательный | Коэффициент масштабирования, применяемый к гравитации всех частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the gravity scale factor for particles in the physics simulation.

`scale` — The scaling factor to be applied to gravity for all particles.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: Регулирование числа обновленных итераций на шаг (с использованием функции physics_world_update_iterations() также может влиять на воздействие силы тяжести на частицы.

[Карточка темы](../Темы/Physics.md#p-c05f430b87c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_gravity_scale.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_gravity_scale.htm)

## physics_particle_set_group_flags

`physics_particle_set_group_flags(group, flags)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно изменить флаги группы для группы частиц.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `group` | `Real` | Обязательный | Группа частиц настраивается. |
| `flags` | `Real` | Обязательный | Флаги, которые должны быть на частице. |

Подсказка имён компилятора — `physics_particle_set_group_flags(group, groupflags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can change the group flags for a group of particles.

`group` — The particle group to set.

`flags` — The flags to set on the particle.

</details>

**Особенности применения**

- Эти флаги групп используют бит-сматривание для создания конечного значения вывода, которое затем проверяется для определения различных основных свойств группы, за исключением тех, которые устанавливаются флагами частиц.

[Карточка темы](../Темы/Physics.md#p-b6a62172f360) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_group_flags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_group_flags.htm)

## physics_particle_set_max_count

`physics_particle_set_max_count(count)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет определять общее допустимое количество частиц в моделировании физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `count` | `Real` | Обязательный | Максимальное количество частиц, которое должно быть разрешено. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will set the total permitted number of particles in a physics simulation.

`count` — The maximum number of particles to permit.

</details>

[Карточка темы](../Темы/Physics.md#p-765137768d99) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_max_count.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_max_count.htm)

## physics_particle_set_radius

`physics_particle_set_radius(radius)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить радиус (в пикселях) частиц в физике.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `radius` | `Real` | Обязательный | радиус (в пикселях) зажимного приспособления для частиц. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the radius (in pixels) for the particles in a physics simulation.

`radius` — The radius (in pixels) of the particle fixture.

</details>

[Карточка темы](../Темы/Physics.md#p-a035e51b5f1e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_radius.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Soft_Body_Particles/physics_particle_set_radius.htm)

## physics_pause_enable

`physics_pause_enable(flag)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет, следует ли делать паузу на моделиру физики или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Bool` | Обязательный | Это можно установить на true, чтобы остановить симуляцию, или false, чтобы начать её снова. |

Подсказка имён компилятора — `physics_pause_enable(pause)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets whether the physics simulation should be paused or not.

`flag` — This can be set to true to pause the simulation, or false to start it again.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это имеет особое значение, если вы хотите деактивировать все образцы объекта в комнате, так как даже при отключении физического тела будет по-прежнему вычисляться и симулироваться в мире физики.
- Обычно для того, чтобы симуляция физики работала, она должна быть непрерывной и не может быть остановлена и запущена, или чтобы объект внезапно переместился из одного места в другое в комнате.

[Карточка темы](../Темы/Physics.md#p-9e61bc85aab8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_pause_enable.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_pause_enable.htm)

## physics_raycast

`physics_raycast(xStart, yStart, xEnd, yEnd, ids, [all_hits], [max_fraction])` → `Array`

**Статус** — Pure=`false`.

Эта функция проверяет физику объектов, предоставленных в соответствии с указанным лучом, и возвращает ряд структур, которые дают хитпоинт, хитпонт (координаты комнаты пересечения), нормальный Х, нормальный Y (нормальное пересечение), фракцию (нормализованное расстояние по лучу пересечения)

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xStart` | `Real` | Обязательный | x положение начала луча. |
| `yStart` | `Real` | Обязательный | Положение y при начале луча. |
| `xEnd` | `Real` | Обязательный | x положение начала луча. |
| `yEnd` | `Real` | Обязательный | Положение y при начале луча. |
| `ids` | `Asset.GMObject|Id.Instance|Array[Id.Instance]|Array[Asset.GMObject]` | Обязательный | Для проверки объекта или идентификатора объекта (или набора идентификаторов объекта или объекта) с целью проверки луча, они должны иметь физико-приспособления |
| `all_hits` | `Bool` | Необязательный | установлен на true, если вы хотите вернуть все хиты, false если вы хотите только ближайший хит - по умолчанию до false |
| `max_fraction` | `Real` | Необязательный | Доля проверочного луча, по умолчанию по умолчанию до 1,0, может быть меньше или больше |

Подсказка имён компилятора — `physics_raycast(xStart,yStart,xEnd,yEnd,ids,[all_hits],[max_fraction],...)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks the physics fixtures of the objects given against the ray specified, it will return an array of structures that will give the hitPointX, hitPointY (the room coordinates of the intersection), normalX, normalY (the normal of the intersection), fraction (the normalised distance down the ray of the intersection)

`xStart` — x position of the start of the ray.

`yStart` — y position of the start of the ray.

`xEnd` — x position of the start of the ray.

`yEnd` — y position of the start of the ray.

`ids` — instance or object id (or an array of instance or object ids) to check the ray against, these should have physics fixtures

`all_hits` — set to true if you want all hits returned, false if you want the closest hit only - defaults to false

`max_fraction` — proportion of the ray to check, defaults to 1.0, can be set to be smaller or larger

</details>

**Особенности применения**

- Вы определяете луч, показывая его начальный и конечный точки.
- Частью мира физики, с которой можно свериться, может быть один объект, один объект или Аррей, содержащий объекты и/или примеры объекта.
- По умолчанию функция возвращает только ближайший хит, но она может вернуть все хиты, если вы установите параметр all_hits на true.

[Карточка темы](../Темы/Physics.md#p-3fe9cea3e2c3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_raycast.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_raycast.htm)

## physics_remove_fixture

`physics_remove_fixture(id, fixture)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция удаляет (или "не-бинды") зажимное приспособление из случая объекта или случая объекта. Это позволяет вам пересмотреть новое зажимное приспособление и привязать его к объекту. Таким образом, вы можете изменить физические свойства объекта без необходимости его уничтожения и воссоздания.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `id` | `Id.Instance,Asset.GMObject` | Обязательный | Идентификатор образца объекта для удаления арматуры из |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | Идентификатор привязочного приспособления, который должен быть удален из образца объекта |

Подсказка имён компилятора — `physics_remove_fixture(inst, id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes (or "un-binds") a fixture from an instance or instances. This permits you to redefine a new fixture and bind that to the instance. In this way you can change the instance's physical properties without having to destroy and re-create it.

`id` — The ID of the instance to remove the fixture from

`fixture` — The ID of the bound fixture that is to be removed from the instance

</details>

**Особенности применения**

- Он требует уникального "ID" связующего приспособления (в соответствии с функцией physics_fixture_bind) и удалит все нынешние физические свойства для примера объекта, что позволит вам переосмыслить новое скрепление и привязать его к случаю объекта.

[Карточка темы](../Темы/Physics.md#p-3e48d8d268e2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_remove_fixture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_remove_fixture.htm)

## physics_set_density

`physics_set_density(fixture, density)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает значение плотности данного соединенного приспособления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | - идентификационный номер привязочного приспособления |
| `density` | `Real` | Обязательный | новое значение плотности, которое должно применяться |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the density value of the given bound fixture.

`fixture` — the ID of the bound fixture

`density` — the new density value to apply

</details>

**Особенности применения**

- Для того чтобы двигатель физики использовал новое значение во всех случаях, вам нужно деактивировать и реактивировать образец физики с использованием phy_active. См. обновление существующих контактов.
- Когда вы прикрепляете крепление к объекту, используя physics_fixture_bind, это возвращает "ID" для соединенного приспособления.

[Карточка темы](../Темы/Physics.md#p-014d43615fbd) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_density.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_density.htm)

## physics_set_friction

`physics_set_friction(fixture, friction)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает значение трения данного соединенного приспособления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | - идентификационный номер привязочного приспособления |
| `friction` | `Real` | Обязательный | новое значение трения, которое должно применяться |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the friction value of the given bound fixture.

`fixture` — the ID of the bound fixture

`friction` — the new friction value to apply

</details>

**Особенности применения**

- Для того чтобы двигатель физики использовал новое значение во всех случаях, вам нужно деактивировать и реактивировать образец физики с использованием phy_active. См. обновление существующих контактов.
- Когда вы прикрепляете крепление к объекту, используя physics_set_friction, это возвращает "ID" для соединенного приспособления.

[Карточка темы](../Темы/Physics.md#p-2d109a70b93e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_friction.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_friction.htm)

## physics_set_restitution

`physics_set_restitution(fixture, restitution)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет восстановительную стоимость данного соединенного приспособления.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `fixture` | `Id.PhysicsFixtureBound` | Обязательный | - идентификационный номер привязочного приспособления |
| `restitution` | `Real` | Обязательный | :: новая применимая стоимость реституции |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the restitution value of the given bound fixture.

`fixture` — the ID of the bound fixture

`restitution` — the new restitution value to apply

</details>

**Особенности применения**

- Для того чтобы двигатель физики использовал новое значение во всех случаях, вам нужно деактивировать и реактивировать образец физики с использованием phy_active. См. обновление существующих контактов.
- Когда вы прикрепляете крепление к объекту, используя physics_fixture_bind, это возвращает "ID" для соединенного приспособления.

[Карточка темы](../Темы/Physics.md#p-6ff8a976234f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_restitution.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/Fixtures/physics_set_restitution.htm)

## physics_test_overlap

`physics_test_overlap(xpos, ypos, angle, obj)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки того, пересекается ли физический корпус вызовного объекта (т.е. любой из его привязок) или будет перекрываться при поворачивании и размещении в данном положении в зале.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xpos` | `Real` | Обязательный | Положение x в комнате для проверки |
| `ypos` | `Real` | Обязательный | Положение y в комнате для проверки |
| `angle` | `Real` | Обязательный | Угол для проверки (в случае вызова объекта) |
| `obj` | `Id.Instance,Asset.GMObject,Constant.Other,Constant.All` | Обязательный | Индекс объекта или идентификатор объекта для проверки или одно из ключевых слов все или другие |

Подсказка имён компилятора — `physics_test_overlap(x, y, angle, obj)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check if the physical body of the calling instance (i.e. any of its bound fixtures) overlaps, or will overlap, when rotated and placed at a given position in the room.

`xpos` — The x position in the room to check

`ypos` — The y position in the room to check

`angle` — The angle to check (of the calling instance)

`obj` — The object index or instance ID to check for, or one of the keywords all or other

</details>

**Особенности применения**

- Аргумент угла - это угол вращения, который есть (или будет иметь) в позиции, подлежащей проверке, и аргумент обжи может быть либо единым идентификатором объекта, индексом объекта, либо одним из ключевых слов.

[Карточка темы](../Темы/Physics.md#p-ab5789cfe9fe) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/physics_test_overlap.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/physics_test_overlap.htm)

## physics_world_create

`physics_world_create(pixeltometrescale)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция будет ассоциировать физику «мир» с комнатой, и все объекты, созданные в комнате, будут вести себя с использованием физики, которая была определена для них и для самого мира.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `pixeltometrescale` | `Real` | Обязательный | , определяет соотношение пикселей на экране и метрах в реальном мире. |

Подсказка имён компилятора — `physics_world_create(PixelToMetreScale)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will associate a physics "world" with the room and all instances created in the room will behave using the physics that has been defined for them and the world itself.

`pixeltometrescale` — defines the ratio of pixels on screen to metres in the real world. A ratio of 32:1 will be specified as 1/32 (or 0.03125).

</details>

**Особенности применения**

- Даже если вы определили физику для своих объектов, без мира, чтобы поместить их в них, они будут по умолчанию к традиционной системе столкновения GameMaker, так что вам нужна эта функция для создания физики для конкретной комнаты либо в объектном событии, либо код создания самой комнаты (это также может быть определено без использования кода в Room Editor).
- Вы заметите, что у нас есть аргумент, который определяет соотношение между размером пикселя и метрами.

[Карточка темы](../Темы/Physics.md#p-261edd7ef840) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_create.htm)

## physics_world_draw_debug

`physics_world_draw_debug(flag)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция нарисует представление мировой физики зала.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `flag` | `Constant.PhysicsDebugFlag` | Обязательный | Значение флага для отображения различных отладочных характеристик |

Подсказка имён компилятора — `physics_world_draw_debug(draw_flags)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will draw a representation of the physics world system of the room.

`flag` — The flag value for showing different debug features

</details>

**Особенности применения**

- Функция может быть использована для отладки, когда у вас возникают проблемы с обеспечением правильного функционирования сцены физики.
- Итак, чтобы нарисовать два из этих вариантов, нам нужно сделать несколько "или" (в GameMaker году это представлено Δ) на обоих из них и сохранить результирующую переменную для функции.
- Что даст вам что-то вроде этого:

[Карточка темы](../Темы/Physics.md#p-3e6dac15477d) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_draw_debug.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_draw_debug.htm)

## physics_world_gravity

`physics_world_gravity(xg, yg)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет гравитация для современного мира физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `xg` | `Real` | Обязательный | x компонент вектора тяжести |
| `yg` | `Real` | Обязательный | y компонент гравитации |

Подсказка имён компилятора — `physics_world_gravity(gx, gy)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the gravity for the current physics world.

`xg` — The x component of the gravity vector

`yg` — The y component of the gravity vector

</details>

**Особенности применения**

- Как и во всех физико-функциях, physics_world_gravity будет работать на объекте только в том случае, если комната имеет физический мир, определенный для нее в Room Editor или с использованием physics_world_create.
- Как вы видите, координаты xg, yg относительно положения 0,0, как определено для мира физики, и сама гравитация рассчитывается как вектор этих двух компонентов.

[Карточка темы](../Темы/Physics.md#p-d71e9e6325ed) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_gravity.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_gravity.htm)

## physics_world_update_iterations

`physics_world_update_iterations(y1)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция определяет количество итераций на шаг, который будет выполнять система физики.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `y1` | `Real` | Обязательный | итерации (на шаг), которые будет выполнять система физики |

Подсказка имён компилятора — `physics_world_update_iterations(iterations)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the number of iterations per step that the physics system will perform.

`y1` — the iterations (per step) that the physics system will perform

</details>

**Особенности применения**

- Все в GameMaker году основано на ступенях, и обычно каждое событие происходит только один раз на шаг.

[Карточка темы](../Темы/Physics.md#p-5ac55603a8ba) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_iterations.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_iterations.htm)

## physics_world_update_speed

`physics_world_update_speed(speed)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция устанавливает количество раз в секунду, которое обновляет физика.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `speed` | `Real` | Обязательный | количество раз в секунду, которое обновляет система физики |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function sets the number of times per second that the physics system updates.

`speed` — the number of times per second that the physics system updates

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ: В настоящее время вы не можете установить это на менее чем комнатную скорость, но будущие обновления могут изменить это.
- GameMaker обновляет вещи, основанные на скорости игры, так что если вы установите их до 30 GameMaker, то пройдёт 30 шагов в течение секунды.

[Карточка темы](../Темы/Physics.md#p-a3e2fd500789) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_speed.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Physics/The_Physics_World/physics_world_update_speed.htm)
