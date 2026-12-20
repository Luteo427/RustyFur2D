# Asset Management / Animation Curves

[Алфавитный указатель](../Функции.md)

## animcurve_channel_evaluate

`animcurve_channel_evaluate(channel_struct, posx)` → `Real`

**Статус** — Pure=`true`.

Эта функция получает значение в определенный момент времени с канала struct.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `channel_struct` | `Struct.AnimCurveChannel` | Обязательный | Направляет канал на оценку struct. |
| `posx` | `Real` | Обязательный | Положение в момент проверки (от 0 до 1). |

Подсказка имён компилятора — `animcurve_channel_evaluate(channel,posx)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the value at a specific point in time from a channel struct.

`channel_struct` — The struct pointer for the channel to evaluate.

`posx` — The position in time to check (from 0 to 1).

</details>

**Особенности применения**

- Вы поставляете struct указатель для канала (как возвращено функцией animcurve_get_channel или как возвращено в кривой анимации struct от функции animcurve_get) и положение "x" (время) вдоль кривого канала для оценки.

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-0287f8327fde) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_evaluate.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_evaluate.htm)

## animcurve_channel_new

`animcurve_channel_new()` → `Struct.AnimCurveChannel`

**Статус** — Pure=`true`.

Эта функция создает новый анимационный канал struct.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new animation curve channel struct.

</details>

**Особенности применения**

- Канал struct имеет следующие переменные:
- По умолчанию, когда вы создадите новый канал struct, переменная имени будет пустой струной, тип будет animcurvetype_linear и итерация будет 16.

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-b71292997a53) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_channel_new.htm)

## animcurve_create

`animcurve_create()` → `Struct.AnimCurve`

**Статус** — Pure=`false`.

Эта функция создает пустую анимационную кривую struct, готовую для того, чтобы вы заполнили данные канала.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates an empty animation curve struct, ready for you to populate with channel data.

</details>

**Особенности применения**

- Функция возвращает указатель к struct и затем используется для добавления каналов и других данных к кривой анимации.
- Когда вы используете эту функцию, созданный struct не будет иметь в ней данных, и для ее использования вы должны добавить по крайней мере один канал, а канал должен иметь дополнительные точки.
- Обратите внимание, что анимационные кривые, созданные таким образом, должны удаляться, когда они больше не нужны, поскольку они будут занимать пространство в памяти, что может привести к утечке памяти, замедлению и в конечном итоге крушению вашей игры.

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-46097f6227bf) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_create.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_create.htm)

## animcurve_destroy

`animcurve_destroy(curve_struct)` → `Undefined`

**Статус** — Pure=`false`.

Эта функция уничтожает анимацию, ранее созданную с функцией animcurve_create().

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `curve_struct` | `Struct.AnimCurve` | Обязательный | Указатель кривой struct, чтобы уничтожить. |

Подсказка имён компилятора — `animcurve_destroy(curve_struct_or_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function destroys an animation curve previously created with the function animcurve_create().

`curve_struct` — The pointer to the curve struct to destroy.

</details>

**Особенности применения**

- Назвав эту функцию, мы удалим из памяти кривую анимации и очистим все каналы или точки, которые она содержит (эти кривые никогда не нужно очищать вручную).

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-10761042e409) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_destroy.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_destroy.htm)

## animcurve_exists

`animcurve_exists(curve_struct_or_id)` → `Bool`

**Статус** — Pure=`true`.

Эта функция возвращается, если данный анимационный кривый актив или анимационный кривый кривая существует и является действительным кривым анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `curve_struct_or_id` | `Asset.GMAnimCurve,Struct.AnimCurve` | Обязательный | Кривая анимации или struct, которые будут проверены. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns if the given Animation Curve Asset or Animation Curve Struct exists and is a valid Animation Curve.

`curve_struct_or_id` — The Animation Curve asset or struct that will be checked.

</details>

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-2119f34868ea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_exists.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_exists.htm)

## animcurve_get

`animcurve_get(curve_id)` → `Struct.AnimCurve`

**Статус** — Pure=`true`.

Эта функция возвращает struct, содержащий все данные для данной кривой анимации.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `curve_id` | `Asset.GMAnimCurve` | Обязательный | ID актива (индекс) кривой анимации для получения. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a struct containing all the data for the given animation curve.

`curve_id` — The asset ID (index) of the animation curve to get.

</details>

**Особенности применения**

- Вы поставляете кривую анимации идентификатор (как определено в Asset Browser), и функция возвращает struct с помощью следующих переменных:
- Каналы переменной в struct — массив, где каждый массив является анимационной кривой канала с данными, относящимися к каналу внутри кривой.
- Как и в случае каналов, точки на одном канале хранятся как структы в массиве, где каждый элемент в массиве является одной точкой struct.

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-e72ab5db9a38) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get.htm)

## animcurve_get_channel

`animcurve_get_channel(curve_struct_or_id, channel_name_or_index)` → `Struct.AnimCurveChannel`

**Статус** — Pure=`true`.

Эта функция возвращает struct, содержащий данные канала для канала, указанного в анимационных кривых, или struct (как возвращено на animcurve_get()).

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `curve_struct_or_id` | `Asset.GMAnimCurve,Struct.AnimCurve` | Обязательный | ID или struct указатель кривой анимации для цели |
| `channel_name_or_index` | `String,Real` | Обязательный | Название канала (строка) или индекс канала (количество) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the struct containing the channel data for the channel specified in an animation curve asset or struct (as returned by animcurve_get()).

`curve_struct_or_id` — The ID or struct pointer of the animation curve to target

`channel_name_or_index` — The channel name (a string) or the channel index (an integer)

</details>

**Особенности применения**

- Вы поставляете кривую анимации ID или struct, а также название канала или индекс, и функция возвращает struct в следующем формате:
- Первый требуемый аргумент - это кривая анимации, как она была определена в Asset Browser, или struct указателя, как возвращена функцией animcurve_create.
- Второй требуемый аргумент - это струна, которая относится к каналу, как он был определен в активе Animation Curve, или вы можете предложить индексную величину, которая от 0 до n1, где n-1 является последним каналом в активе кривой (например: если анимационный кривая имеет 4 канала, то они будут индексированы от 0 до 3).

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-43255314d4b6) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel.htm)

## animcurve_get_channel_index

`animcurve_get_channel_index(curve_struct_or_id, channel_name)` → `Real`

**Статус** — Pure=`true`.

Эта функция возвращает значение индекса для любого канала кривой анимации. Обратите внимание, что если кривая или канал не существует, то вы получите ошибку.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `curve_struct_or_id` | `Struct.AnimCurve` | Обязательный | ID или struct указатель кривой анимации для цели |
| `channel_name` | `String` | Обязательный | Название канала. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns the index value for any given animation curve channel. Note that if the curve or channel does not exist then you will get an error.

`curve_struct_or_id` — The ID or struct pointer of the animation curve to target

`channel_name` — The channel name.

</details>

**Особенности применения**

- Вы поставляете кривую анимации ID или struct, где ID кривая является названием кривой анимации, как она была определена в Asset Browser, или struct указателя, возвращенного функцией animcurve_create.

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-d55c67e3c427) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_get_channel_index.htm)

## animcurve_point_new

`animcurve_point_new()` → `Struct.AnimCurvePoint`

**Статус** — Pure=`true`.

Эта функция создает новые точки struct (позиции, значение), которые добавляются к каналу анимации.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function creates a new points struct (posx, value) to be added to an animation curve channel.

</details>

**Особенности применения**

- При создании точка struct пуста, и для получения точечных данных необходимо установить следующие переменные:
- Каждая точка struct, которую вы создаете, должна быть добавлена в массив, и это массив, который добавлен к переменной каналов анимации канала struct (как показано в примере ниже).

[Карточка темы](../Темы/Asset_Management-Animation_Curves.md#p-4232832531e3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_point_new.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Animation_Curves/animcurve_point_new.htm)
