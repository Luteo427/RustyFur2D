# AudioExtensions

[Все модули](README.md)

## `` AudioParameterControllerInterface:ResetParameters ``

Сбрасывает все параметры до начальных значений.

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

`` /Script/AudioExtensions.AudioParameterControllerInterface:ResetParameters ``

## `` AudioParameterControllerInterface:SetBoolArrayParameter ``

Задаёт именованный массив логических значений

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<bool> `` | out, reference, const | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetBoolArrayParameter ``

## `` AudioParameterControllerInterface:SetBoolParameter ``

Задаёт именованное логическое значение

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InBool `` | `` bool `` | — | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetBoolParameter ``

## `` AudioParameterControllerInterface:SetFloatArrayParameter ``

Задаёт именованный массив плавающих значений

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<float> `` | out, reference, const | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetFloatArrayParameter ``

## `` AudioParameterControllerInterface:SetFloatParameter ``

Задаёт именованное плавающее значение

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InFloat `` | `` float `` | — | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetFloatParameter ``

## `` AudioParameterControllerInterface:SetIntArrayParameter ``

Задаёт именованный массив Int32

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetIntArrayParameter ``

## `` AudioParameterControllerInterface:SetIntParameter ``

Задаёт именованное Int32

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InInt `` | `` int32 `` | — | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetIntParameter ``

## `` AudioParameterControllerInterface:SetObjectArrayParameter ``

Задаёт именованный массив UObject

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetObjectArrayParameter ``

## `` AudioParameterControllerInterface:SetObjectParameter ``

Задаёт именованный UObject

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` UObject* `` | — | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetObjectParameter ``

## `` AudioParameterControllerInterface:SetParameters_Blueprint ``

Задаёт массив пакета параметров

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InParameters `` | `` TArray<FAudioParameter> `` | out, reference, const | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetParameters_Blueprint ``

## `` AudioParameterControllerInterface:SetStringArrayParameter ``

Задаёт именованный массив строк

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetStringArrayParameter ``

## `` AudioParameterControllerInterface:SetStringParameter ``

Задаёт именованную строку

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |
| `` InValue `` | `` FString `` | — | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetStringParameter ``

## `` AudioParameterControllerInterface:SetTriggerParameter ``

Выполняет именованный триггер.  *Не* кэширует значение триггера, поэтому выполняется,
только если звук уже воспроизводится.  Если триггер следует выполнить немедленно (если воспроизведение активно)
и вызывать его при инициализации для всех будущих экземпляров, вызовите \'SetBoolParameter\' с предполагаемым
начальным поведением триггера (true, если триггер следует активировать при инициализации, false в противном случае).

Результат — `` void ``.

Категория — Audio|Parameter.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | — | — |

`` /Script/AudioExtensions.AudioParameterControllerInterface:SetTriggerParameter ``

## `` AudioPropertiesSheetAssetBase:CopyToObjectProperties ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — AudioProperties.

Флаги — Native, Public, BlueprintCallable, EditorOnly, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetObject `` | `` UObject* `` | — | — |

`` /Script/AudioExtensions.AudioPropertiesSheetAssetBase:CopyToObjectProperties ``

