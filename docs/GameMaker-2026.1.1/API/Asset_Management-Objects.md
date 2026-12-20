# Asset Management / Objects

[Алфавитный указатель](../Функции.md)

## event_inherited

`event_inherited()` → `Undefined`

**Статус** — Pure=`false`.

Эта функция вызовет текущее событие родительского объекта в примере объекта.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will call the current event of the parent object of the instance.

</details>

**Особенности применения**

- Обычно, когда объект имеет родительский объект, он автоматически наследует все те же события, что и родитель, но если (например), ваш родитель объект имеет Create событие и вы добавляете один к вашему ребенку объект, который решает изменить событие родителя, все объектные примеры объекта ребенка будут проходить новое Create событие, которое вы добавили, а не то, что в материнском объекте.

[Карточка темы](../Темы/Asset_Management-Objects.md#p-37c90bb60cb2) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_inherited.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_inherited.htm)

## event_perform

`event_perform(type, numb)` → `Undefined`

**Статус** — Pure=`false`.

Данная функция будет выполнять указанное событие с указанным аргументом для объекта, осуществляющего код.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.EventType` | Обязательный | Тип мероприятия для исполнения. |
| `numb` | `Constant.EventNumber,Real,Constant.VirtualKey,Asset.GMObject` | Обязательный | Константа конкретного события или значение, если необходимо (иными словами, просто используйте 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will perform the specified event, with the designated argument, for the instance running the code.

`type` — The type of event to perform.

`numb` — The specific event constant or value, if one is necessary (otherwise, just use 0).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Асинхронные события можно назвать event_perform_async.
- Например, если вы решите провести событие Key Pressed ev_keypress, это событие будет спущено, но соответствующий ключ не будет признан нажатием.
- В приведенной ниже таблице указаны все константы, которые включены в GameMaker для ссылок на типы событий, а также их число.

[Карточка темы](../Темы/Asset_Management-Objects.md#p-c0f918dcaad7) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform.htm)

## event_perform_async

`event_perform_async(type, ds_map)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция используется для выполнения любого из асинхронных мероприятий, предусмотренных в GameMaker году.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `type` | `Constant.AsyncEventType` | Обязательный | Тип мероприятия для исполнения. |
| `ds_map` | `Id.DsMap` | Обязательный | Карта DS для использования как async_load в названном событии. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to perform any one of the Asynchronous Events provided in GameMaker.

`type` — The type of event to perform.

`ds_map` — The DS map to use as async_load in the called event.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Карта DS, указанная во втором аргументе, не должна уничтожаться вручную, поскольку она автоматически будет уничтожена функцией после выполнения события Async.
- Неасинхронные события можно назвать event_perform.

[Карточка темы](../Темы/Asset_Management-Objects.md#p-dffcd7226dc8) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_async.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_async.htm)

## event_perform_object

`event_perform_object(obj, type, numb)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция работает так же, как event_perform(), за исключением того, что на этот раз вы можете указать события из другого объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Any` | Обязательный | Объект, который должен был вызвать событие. |
| `type` | `Constant.EventType` | Обязательный | Тип мероприятия для исполнения. |
| `numb` | `Constant.EventNumber,Real,Constant.VirtualKey,Asset.GMObject` | Обязательный | Если необходимо, то конкретное событие (иными словами, просто используйте 0). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function works the same as event_perform() except that this time you can specify events from another object.

`obj` — The object that should have its event triggered.

`type` — The type of event to perform.

`numb` — The specific event, if one is necessary (otherwise, just use 0).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Действия в случае вызова с этой функцией применяются к текущему случаю объекта, а не к возражениям против образцов данного объекта.
- Это будет выполнять событие, связанное с Keyboard Chack Pressed &gt; W ключ от объекта "obj_Player" в текущем случае объекта.

[Карточка темы](../Темы/Asset_Management-Objects.md#p-aba9f48c60b0) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_object.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_perform_object.htm)

## event_user

`event_user(numb)` → `Undefined`

**Статус** — Pure=`false`.

С этой функцией вы говорите объекту запускать действия или коды, которые были установлены в одном из 16 событий, определенных пользователем. Эти события можно назвать только таким образом, или используя функцию event_perform.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `numb` | `Real` | Обязательный | Количество звонков, от 0 до 15. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you tell the instance to run the actions or code that has been placed within one of the 16 user-defined events. These events can only be called in this way, or using the event_perform function.

`numb` — The number of event to call, between 0 and 15.

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-1b9c71f4775a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_user.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/Object_Events/event_user.htm)

## object_exists

`object_exists(obj)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращает, существует ли объект с указанным индексом или нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки. |

Подсказка имён компилятора — `object_exists(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns whether an object with the specified index exists or not.

`obj` — The index of the object to check.

</details>

**Особенности применения**

- Эта функция уничтожает все объектные примеры данного объекта.

[Карточка темы](../Темы/Asset_Management-Objects.md#p-fe1c8c9240dc) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_exists.htm)

## object_get_mask

`object_get_mask(obj)` → `Asset.GMSprite`

**Статус** — Pure=`true`.

Эта функция будет указывать вам, есть ли у объекта, который вы проверяете, индекс маски или нет, и если это так, то он вернет индекс этой маски, или -1, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки |

Подсказка имён компилятора — `object_get_mask(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you whether the object you are checking has a mask index or not, and if it does then it will return the index of that mask, or -1 if it does not.

`obj` — The index of the object to check

</details>

**Особенности применения**

- Обратите внимание, что это не объектная функция!

[Карточка темы](../Темы/Asset_Management-Objects.md#p-5f72f0c866d3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_mask.htm)

## object_get_name

`object_get_name(obj)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя как строку указанного объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки. |

Подсказка имён компилятора — `object_get_name(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name as a string of the specified object.

`obj` — The index of the object to check.

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-e56c5511fdd9) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_name.htm)

## object_get_parent

`object_get_parent(obj)` → `Asset.GMObject`

**Статус** — Pure=`true`.

Эта функция даст вам object_index любой родитель, который был назначен к указанному объекту, или же возвратит -100, чтобы показать, что у объекта нет назначенного к нему родителя, или -1, если проверяемый объект не существует.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки |

Подсказка имён компилятора — `object_get_parent(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will get you the object_index of any parent that has been assigned to the specified object, or else return -100 to show that the object has no parent assigned to it, or -1 if the object being checked does not exist.

`obj` — The index of the object to check

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-a1e0714e18cf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_parent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_parent.htm)

## object_get_persistent

`object_get_persistent(obj)` → `Bool`

**Статус** — Pure=`true`.

Эта функция покажет вам, был ли объект, который вы проверяете, обозначен как "терпимый" или нет. Устойчивый объект - это объект, который может привести к тому, что любой объект будет перевозиться из комнаты в комнату, если только они не будут явно уничтожены.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки. |

Подсказка имён компилятора — `object_get_persistent(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you whether the object you are checking has been flagged as "persistent" or not. A persistent object is one that will cause any instances of it to be carried through from room to room unless they are explicitly destroyed.

`obj` — The index of the object to check.

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-5324974f7729) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_persistent.htm)

## object_get_physics

`object_get_physics(obj)` → `Bool`

**Статус** — Pure=`true`.

Эта функция покажет вам, был ли объект, который вы проверяете, обозначен как "физический прикреплён".

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки. |

Подсказка имён компилятора — `object_get_physics(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you whether the object you are checking has been flagged as "physics-enabled".

`obj` — The index of the object to check.

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-c753d3ecc26e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_physics.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_physics.htm)

## object_get_solid

`object_get_solid(obj)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет указывать, был ли объект, который вы проверяете, обозначен как "твердый" или нет. Твердый объект создает специальное столкновение при использовании традиционной системы столкновения (т.е. физический мир отключен).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки. |

Подсказка имён компилятора — `object_get_solid(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you whether the object you are checking has been flagged as "solid" or not. A solid object generates a special collision event when using the traditional collision system (i.e.: the physics world is off).

`obj` — The index of the object to check.

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-f92e90d1787e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_solid.htm)

## object_get_sprite

`object_get_sprite(obj)` → `Asset.GMSprite`

**Статус** — Pure=`true`.

Эта функция будет указывать вам, имеет ли объект, который вы проверяете, изображение sprite или нет, и если это делает, то он возвращает индекс этого sprite изображения, или -1, если нет.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки |

Подсказка имён компилятора — `object_get_sprite(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you whether the object you are checking has a sprite or not, and if it does then it will return the index of that sprite, or -1 if it does not.

`obj` — The index of the object to check

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-d5bb48535125) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_sprite.htm)

## object_get_visible

`object_get_visible(obj)` → `Bool`

**Статус** — Pure=`true`.

Эта функция будет указывать, был ли объект, который вы проверяете, обозначен как "видимый" (запустить его ничье событие) или нет (не запускает свое ничье событие).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Указатель объекта для проверки. |

Подсказка имён компилятора — `object_get_visible(ind)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will tell you whether the object you are checking has been flagged as "visible" (runs its draw event) or not (does not run its draw event).

`obj` — The index of the object to check.

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-1801e4e6c4ed) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_get_visible.htm)

## object_is_ancestor

`object_is_ancestor(obj, par)` → `Bool`

**Статус** — Pure=`true`.

Эта функция может использоваться для проверки объекта и определения того, является ли он предком другого объекта.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `obj` | `Asset.GMObject` | Обязательный | Объект, который проверяется как ребенок. |
| `par` | `Asset.GMObject` | Обязательный | Объект, который проверяется как предок (родитель). |

Подсказка имён компилятора — `object_is_ancestor(ind_child,ind_parent)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function can be used to check an object and see if it is an ancestor or not of another object.

`obj` — The object that is being checked as the child.

`par` — The object that is being checked as the ancestor (parent).

</details>

[Карточка темы](../Темы/Asset_Management-Objects.md#p-d8a0d3582f6e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_is_ancestor.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_is_ancestor.htm)

## object_set_mask

`object_set_mask(index, spr)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить mask_index определённого объекта. Вы можете установить это на -1 для удаления изображения маски и таким образом по умолчанию к маске, определенной для спрайта объекта (или без масок, если не было выбрано спрайта).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMObject` | Обязательный | Индекс объекта, который следует изменить. |
| `spr` | `Asset.GMSprite` | Обязательный | Новый спрайт для маски объекта. |

Подсказка имён компилятора — `object_set_mask(ind,spr)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the mask_index of a specific object. You can set this to -1 to remove a mask sprite and so default to the mask defined for the sprite of the object (or no masks if no sprite has been chosen).

`index` — The index of the object to change.

`spr` — The new sprite to use as the object's mask.

</details>

**Особенности применения**

- Обратите внимание, что это не объектная функция!

[Карточка темы](../Темы/Asset_Management-Objects.md#p-43d823669368) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_mask.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_mask.htm)

## object_set_persistent

`object_set_persistent(index, pers)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить стойкость конкретного объекта. Устойчивый объект "перевозится" из комнаты в комнату и поддерживает свои свойства постоянно.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMObject` | Обязательный | Индекс объекта, который следует изменить. |
| `pers` | `Bool` | Обязательный | Следует ли указывать объект как стойкий (true) или нет (false). |

Подсказка имён компилятора — `object_set_persistent(ind,pers)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the persistence of a specific object. A persistent object is "carried over" from room to room and maintains its properties at all times.

`index` — The index of the object to change.

`pers` — Whether the object should be flagged as persistent (true) or not (false).

</details>

**Особенности применения**

- Когда вы создаете экземпляр объекта с стойкостью, включённой в комнату, ему присваивается слой или глубина (в зависимости от функции, которую вы использовали для создания объекта).
- Обратите внимание, что это не объектная функция!

[Карточка темы](../Темы/Asset_Management-Objects.md#p-36dad27dd962) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_persistent.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_persistent.htm)

## object_set_solid

`object_set_solid(index, solid)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно пометить конкретный объект как твердый или нет. Это означает, что все объекты, созданные после изменения твердого объекта, будут созданы с помощью этого нового состояния, в то время как объекты, которые уже находятся в комнате, не могут быть затронуты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMObject` | Обязательный | Индекс объекта, который следует изменить. |
| `solid` | `Bool` | Обязательный | Новая твердость объекта (true=твердый, false=не твердый). |

Подсказка имён компилятора — `object_set_solid(ind,solid)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can flag a specific object as being solid or not. This means that all instances of this object that are created after solid has been changed will be created with this new state, while instances that are already in the room may not be affected.

`index` — The index of the object to change.

`solid` — The new solidity of the object (true=solid, false=not solid).

</details>

**Особенности применения**

- Обратите внимание, что это не объектная функция!

[Карточка темы](../Темы/Asset_Management-Objects.md#p-d6f5487814ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_solid.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_solid.htm)

## object_set_sprite

`object_set_sprite(index, spr)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно установить индекс спрайтного изображения конкретного объекта. Это означает, что все примеры объекта, созданные после изменения sprite_index, будут созданы с помощью этого нового sprite_index, в то время как объекты, которые уже находятся в комнате, не могут быть затронуты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMObject` | Обязательный | Индекс объекта, который следует изменить. |
| `spr` | `Asset.GMSprite` | Обязательный | Изображение для обозначения объекта. |

Подсказка имён компилятора — `object_set_sprite(ind,spr)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can set the sprite index of a specific object. This means that all instances of this object that are created after the sprite_index has been changed will be created with this new sprite_index, while instances that are already in the room may not be affected.

`index` — The index of the object to change.

`spr` — The sprite to assign to the object.

</details>

**Особенности применения**

- Обратите внимание, что это не объектная функция!

[Карточка темы](../Темы/Asset_Management-Objects.md#p-520c35ee6f46) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_sprite.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_sprite.htm)

## object_set_visible

`object_set_visible(index, vis)` → `Undefined`

**Статус** — Pure=`false`.

С помощью функции можно пометить конкретный объект как видимый или нет. Это означает, что все образцы объекта, созданные после изменения этого объекта, будут созданы с помощью этого нового состояния, в то время как объекты, которые уже находятся в комнате, не могут быть затронуты.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMObject` | Обязательный | Индекс объекта, который следует изменить. |
| `vis` | `Bool` | Обязательный | Новая видимость объекта (true=видимая, false=невидимая). |

Подсказка имён компилятора — `object_set_visible(ind,vis)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

With this function you can flag a specific object as being visible or not. This means that all instances of this object that are created after visible has been changed will be created with this new state, while instances that are already in the room may not be affected.

`index` — The index of the object to change.

`vis` — The new visibility of the object (true=visible, false=invisible).

</details>

**Особенности применения**

- Обратите внимание, что это не объектная функция!

[Карточка темы](../Темы/Asset_Management-Objects.md#p-39c638a8593b) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_visible.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Objects/object_set_visible.htm)
