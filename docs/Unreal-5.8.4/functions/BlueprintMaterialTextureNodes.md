# BlueprintMaterialTextureNodes

[Все модули](README.md)

## `` BlueprintMaterialTextureNodesBPLibrary:CreateMIC_EditorOnly ``

Создаёт новый постоянный ресурс экземпляра материала
Работает только в редакторе

Результат — `` UMaterialInstanceConstant* ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` Name `` | `` FString `` | — | `` MIC_ `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:CreateMIC_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:RenderTarget_SampleRectangle_EditorOnly ``

Делает выборку массива значений из динамической 2D-текстуры. В настоящее время поддерживается только 4 формата канала.
Работает только в редакторе

Результат — `` TArray<FLinearColor> ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` InRect `` | `` FLinearColor `` | — | — |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:RenderTarget_SampleRectangle_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:RenderTarget_SampleUV_EditorOnly ``

Делает выборку значения из динамической 2D-текстуры. В настоящее время поддерживается только 4 формата канала.
Работает только в редакторе

Результат — `` FLinearColor ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRenderTarget `` | `` UTextureRenderTarget2D* `` | — | — |
| `` UV `` | `` FVector2D `` | — | — |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:RenderTarget_SampleUV_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICBlendMode_EditorOnly ``

Переопределяет режим смешивания константы экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` BlendMode `` | `` TEnumAsByte<EBlendMode> `` | — | `` BLEND_Opaque `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICBlendMode_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICDitheredLODTransition_EditorOnly ``

Переопределяет режим смешивания константы экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` DitheredLODTransition `` | `` bool `` | — | `` false `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICDitheredLODTransition_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICIsThinSurface_EditorOnly ``

Переопределяет настройку IsThinSurface константы экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` bIsThinSurface `` | `` bool `` | — | `` false `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICIsThinSurface_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICScalarParam_EditorOnly ``

Задаёт значение "Скалярный параметр" в константе экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParamName `` | `` FString `` | — | `` test `` |
| `` Value `` | `` float `` | — | `` 0.000000 `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICScalarParam_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICShadingModel_EditorOnly ``

Переопределяет модель затенения константы экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ShadingModel `` | `` TEnumAsByte<EMaterialShadingModel> `` | — | `` MSM_DefaultLit `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICShadingModel_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICTextureParam_EditorOnly ``

Задаёт значение "Параметр текстуры" в константе экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParamName `` | `` FString `` | — | — |
| `` Texture `` | `` UTexture2D* `` | — | `` None `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICTextureParam_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICTwoSided_EditorOnly ``

Переопределяет настройку "Двухсторонний" константы экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` TwoSided `` | `` bool `` | — | `` false `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICTwoSided_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:SetMICVectorParam_EditorOnly ``

Задаёт значение "Векторный параметр" в константе экземпляра материала
Работает только в редакторе

Результат — `` bool ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Material `` | `` UMaterialInstanceConstant* `` | — | — |
| `` ParamName `` | `` FString `` | — | — |
| `` Value `` | `` FLinearColor `` | — | `` (R=0.000000,G=0.000000,B=0.000000,A=0.000000) `` |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:SetMICVectorParam_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:Texture2D_SampleUV_EditorOnly ``

Делает выборку текселя из 2D-текстуры с сжатием VectorDisplacement

Результат — `` FLinearColor ``.

Категория — Rendering.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Texture `` | `` UTexture2D* `` | — | — |
| `` UV `` | `` FVector2D `` | — | — |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:Texture2D_SampleUV_EditorOnly ``

## `` BlueprintMaterialTextureNodesBPLibrary:UpdateMIC ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Static, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MIC `` | `` UMaterialInstanceConstant* `` | — | — |

`` /Script/BlueprintMaterialTextureNodes.BlueprintMaterialTextureNodesBPLibrary:UpdateMIC ``

