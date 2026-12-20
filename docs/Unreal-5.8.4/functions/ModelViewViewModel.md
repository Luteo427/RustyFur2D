# ModelViewViewModel

[Все модули](README.md)

## `` MVVMBlueprintLibrary:SetViewModelByClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — MVVM | Utilities.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Widget `` | `` UUserWidget* `` | — | — |
| `` ViewModel `` | `` TScriptInterface<INotifyFieldValueChanged> `` | — | — |

`` /Script/ModelViewViewModel.MVVMBlueprintLibrary:SetViewModelByClass ``

## `` MVVMConversionLibrary:Conv_BoolToSlateVisibility ``

Конвертирует логическое значение в видимость Slate.

Результат — `` ESlateVisibility ``.

Категория — Widget.

Флаги — Final, Native, Static, Private, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bIsVisible `` | `` bool `` | — | — |
| `` TrueVisibility `` | `` ESlateVisibility `` | — | `` Visible `` |
| `` FalseVisibility `` | `` ESlateVisibility `` | — | `` Collapsed `` |

`` /Script/ModelViewViewModel.MVVMConversionLibrary:Conv_BoolToSlateVisibility ``

## `` MVVMFontConversionLibrary:Conv_SetScalarParameter ``

Устанавливает скалярное значение на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetScalarParameter ``

## `` MVVMFontConversionLibrary:Conv_SetScalarParameterMID ``

Устанавливает скалярное значение на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param Material              Материал, задаваемый на шрифте
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetScalarParameterMID ``

## `` MVVMFontConversionLibrary:Conv_SetTextureParameter ``

Устанавливает значение текста на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` UTexture* `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetTextureParameter ``

## `` MVVMFontConversionLibrary:Conv_SetTextureParameterMID ``

Устанавливает значение текста на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param Material              Материал, задаваемый на шрифте
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` UTexture* `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetTextureParameterMID ``

## `` MVVMFontConversionLibrary:Conv_SetVectorParameter ``

Устанавливает векторное значение на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FLinearColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetVectorParameter ``

## `` MVVMFontConversionLibrary:Conv_SetVectorParameterMID ``

Устанавливает векторное значение на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param Material              Материал, задаваемый на шрифте
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FLinearColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetVectorParameterMID ``

## `` MVVMFontConversionLibrary:Conv_SetVectorParameterMID_FColor ``

Устанавливает векторное значение на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param Material              Материал, задаваемый на шрифте
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetVectorParameterMID_FColor ``

## `` MVVMFontConversionLibrary:Conv_SetVectorParameter_FColor ``

Устанавливает векторное значение на материале шрифта, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Font                  Шрифт с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateFontInfo ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Font `` | `` FSlateFontInfo `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMFontConversionLibrary:Conv_SetVectorParameter_FColor ``

## `` MVVMGameSubsystem:GetViewModelCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMVVMViewModelCollectionObject* ``.

Категория — Viewmodel.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ModelViewViewModel.MVVMGameSubsystem:GetViewModelCollection ``

## `` MVVMPanelWidgetViewExtension:BP_SetItems ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — PanelWidget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InItems `` | `` TArray<UObject*> `` | out, reference, const | — |

`` /Script/ModelViewViewModel.MVVMPanelWidgetViewExtension:BP_SetItems ``

## `` MVVMPanelWidgetViewExtension:OnItemsChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/ModelViewViewModel.MVVMPanelWidgetViewExtension:OnItemsChanged__DelegateSignature ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetScalarParameter ``

Устанавливает скалярное значение на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetScalarParameter ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetScalarParameterMID ``

Устанавливает скалярное значение на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, на который нам нужно задать параметр
@param Material              Материал, задаваемый для кисти
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` float `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetScalarParameterMID ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetTextureParameter ``

Устанавливает значение текстуры на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` UTexture* `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetTextureParameter ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetTextureParameterMID ``

Устанавливает значение текстуры на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, на который нам нужно задать параметр
@param Material              Материал, задаваемый для кисти
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` UTexture* `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetTextureParameterMID ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetVectorParameter ``

Устанавливает значение вектора на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FLinearColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetVectorParameter ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetVectorParameterMID ``

Устанавливает значение вектора на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, на который нам нужно задать параметр
@param Material              Материал, задаваемый для кисти
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FLinearColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetVectorParameterMID ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetVectorParameterMID_FColor ``

Устанавливает значение вектора на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, на который нам нужно задать параметр
@param Material              Материал, задаваемый для кисти
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` Material `` | `` UMaterialInterface* `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetVectorParameterMID_FColor ``

## `` MVVMSlateBrushConversionLibrary:Conv_SetVectorParameter_FColor ``

Устанавливает значение вектора на материале кисти, исходя из предположения, что он существует, нужным образом обрабатывает существование MID

@param Brush                 Кисть с материалом, которому нам нужно задать параметр
@param ParameterName Задаваемое название параметра материала
@param Value                 Значение, задаваемое в параметре материала

Результат — `` FSlateBrush ``.

Категория — Widget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Brush `` | `` FSlateBrush `` | — | — |
| `` ParameterName `` | `` FName `` | — | — |
| `` Value `` | `` FColor `` | — | — |

`` /Script/ModelViewViewModel.MVVMSlateBrushConversionLibrary:Conv_SetVectorParameter_FColor ``

## `` MVVMSubsystem:DoesWidgetTreeContainedWidget ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WidgetTree `` | `` UWidgetTree* `` | const | — |
| `` ViewWidget `` | `` UWidget* `` | const | — |

`` /Script/ModelViewViewModel.MVVMSubsystem:DoesWidgetTreeContainedWidget ``

## `` MVVMSubsystem:GetGlobalViewModelCollection ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMVVMViewModelCollectionObject* ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ModelViewViewModel.MVVMSubsystem:GetGlobalViewModelCollection ``

## `` MVVMSubsystem:K2_CompareFloatValues ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Operation `` | `` EMVVMConditionOperation `` | — | — |
| `` Value `` | `` float `` | — | — |
| `` CompareValue `` | `` float `` | — | — |
| `` CompareMaxValue `` | `` float `` | — | `` 0.000000 `` |

`` /Script/ModelViewViewModel.MVVMSubsystem:K2_CompareFloatValues ``

## `` MVVMSubsystem:K2_GetAvailableBinding ``

@return Возвращает AvailableBinding из BindingName.

Результат — `` FMVVMAvailableBinding ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | const | — |
| `` BindingName `` | `` FMVVMBindingName `` | — | — |
| `` Accessor `` | `` UClass* `` | const | — |

`` /Script/ModelViewViewModel.MVVMSubsystem:K2_GetAvailableBinding ``

## `` MVVMSubsystem:K2_GetAvailableBindings ``

@return Возвращает список всех AvailableBindings, доступных для данного класса.

Результат — `` TArray<FMVVMAvailableBinding> ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | const | — |
| `` Accessor `` | `` UClass* `` | const | — |

`` /Script/ModelViewViewModel.MVVMSubsystem:K2_GetAvailableBindings ``

## `` MVVMSubsystem:K2_GetViewFromUserWidget ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMVVMView* ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` UserWidget `` | `` UUserWidget* `` | const | — |

`` /Script/ModelViewViewModel.MVVMSubsystem:K2_GetViewFromUserWidget ``

## `` MVVMView:AreBindingsInitialized ``

Привязки были инициализированы вручную или автоматически.

Результат — `` bool ``.

Категория — View.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ModelViewViewModel.MVVMView:AreBindingsInitialized ``

## `` MVVMView:AreEventsInitialized ``

События были инициализированы вручную или автоматически.

Результат — `` bool ``.

Категория — View.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ModelViewViewModel.MVVMView:AreEventsInitialized ``

## `` MVVMView:AreSourcesInitialized ``

Источники были инициализированы вручную или автоматически.

Результат — `` bool ``.

Категория — View.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/ModelViewViewModel.MVVMView:AreSourcesInitialized ``

## `` MVVMView:AreSourcesValidForBinding ``

Проверяет пригодность для привязки всех исходных привязок (объектов Src / Dst)
Пока используется для проверки безопасность активации последующих эффектов функций асинхронного преобразования.

Результат — `` bool ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BindingKey `` | `` int32 `` | — | — |

`` /Script/ModelViewViewModel.MVVMView:AreSourcesValidForBinding ``

## `` MVVMView:AreSourcesValidForEvent ``

Задать модель просмотра с указанным именем.
Модель просмотра должна быть настраиваемой, и тип должен соответствовать (дочернему элементу определённой модели просмотра).
Если просмотр инициализирован, все привязки, использующие эту модель просмотра, будут повторно выполнены с её новым экземпляром.

Результат — `` bool ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Private, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EventKey `` | `` int32 `` | — | — |

`` /Script/ModelViewViewModel.MVVMView:AreSourcesValidForEvent ``

## `` MVVMView:ExecuteViewModelBindings ``

Выполняет все привязки, используемые моделью представления.

Результат — `` bool ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewModelName `` | `` FName `` | — | — |

`` /Script/ModelViewViewModel.MVVMView:ExecuteViewModelBindings ``

## `` MVVMView:GetViewModel ``

Найти и вернуть модель просмотра с указанным названием.

Результат — `` TScriptInterface<INotifyFieldValueChanged> ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewModelName `` | `` FName `` | — | — |

`` /Script/ModelViewViewModel.MVVMView:GetViewModel ``

## `` MVVMView:InitializeBindings ``

Инициализировать привязки, если они ещё не инициализированы.
Инициализация привязок приведёт к их выполнению.

Результат — `` void ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelViewViewModel.MVVMView:InitializeBindings ``

## `` MVVMView:InitializeEvents ``

Инициализировать события, если они ещё не инициализированы.

Результат — `` void ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelViewViewModel.MVVMView:InitializeEvents ``

## `` MVVMView:InitializeSources ``

Инициализировать источники, если они ещё не инициализированы.
Инициализация источников также инициализирует привязки, если включена настройка bInitializeBindingsOnConstruct.
@note Источниками могут быть модели просмотра или любые другие объекты, используемые привязкой.

Результат — `` void ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelViewViewModel.MVVMView:InitializeSources ``

## `` MVVMView:SetViewModel ``

Задать модель просмотра с указанным именем.
Модель просмотра должна быть настраиваемой, и тип должен соответствовать (дочернему элементу определённой модели просмотра).
Если просмотр инициализирован, все привязки, использующие эту модель просмотра, будут повторно выполнены с её новым экземпляром.

Результат — `` bool ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewModelName `` | `` FName `` | — | — |
| `` ViewModel `` | `` TScriptInterface<INotifyFieldValueChanged> `` | — | — |

`` /Script/ModelViewViewModel.MVVMView:SetViewModel ``

## `` MVVMView:SetViewModelByClass ``

Задать первую модель просмотра, соответствующую конкретному указанному типу. Если таковая не найдена, задать первую модель просмотра, соответствующую дочернему элементу указанного типа
Модель просмотра должна быть настраиваемой, и у неё должно быть допустимое имя.
Если просмотр инициализирован, все привязки, использующие эту модель просмотра, будут повторно выполнены с её новым экземпляром.

Результат — `` bool ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewValue `` | `` TScriptInterface<INotifyFieldValueChanged> `` | — | — |

`` /Script/ModelViewViewModel.MVVMView:SetViewModelByClass ``

## `` MVVMView:UninitializeBindings ``

Отменить инициализацию привязок, если они уже инициализированы.

Результат — `` void ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelViewViewModel.MVVMView:UninitializeBindings ``

## `` MVVMView:UninitializeEvents ``

Отменить инициализацию событий, если они уже инициализированы.

Результат — `` void ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelViewViewModel.MVVMView:UninitializeEvents ``

## `` MVVMView:UninitializeSources ``

Отменить инициализацию источников, если они уже инициализированы.
Это приведёт к отмене инициализации привязок.

Результат — `` void ``.

Категория — View.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/ModelViewViewModel.MVVMView:UninitializeSources ``

## `` MVVMViewModelBase:K2_AddFieldValueChangedDelegate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — FieldNotify.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FieldId `` | `` FFieldNotificationId `` | — | — |
| `` Delegate `` | `` FFieldValueChangedDynamicDelegate `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelBase:K2_AddFieldValueChangedDelegate ``

## `` MVVMViewModelBase:K2_BroadcastFieldValueChanged ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — FieldNotify.

Флаги — Final, RequiredAPI, Native, Protected, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FieldId `` | `` FFieldNotificationId `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelBase:K2_BroadcastFieldValueChanged ``

## `` MVVMViewModelBase:K2_RemoveFieldValueChangedDelegate ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — FieldNotify.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FieldId `` | `` FFieldNotificationId `` | — | — |
| `` Delegate `` | `` FFieldValueChangedDynamicDelegate `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelBase:K2_RemoveFieldValueChangedDelegate ``

## `` MVVMViewModelBase:K2_SetPropertyValue ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Viewmodel.

Флаги — Final, RequiredAPI, Native, Protected, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldValue `` | `` int32 `` | out, reference, const | — |
| `` NewValue `` | `` int32 `` | out, reference, const | — |

`` /Script/ModelViewViewModel.MVVMViewModelBase:K2_SetPropertyValue ``

## `` MVVMViewModelCollectionObject:AddViewModelInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Viewmodel.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FMVVMViewModelContext `` | — | — |
| `` ViewModel `` | `` UMVVMViewModelBase* `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelCollectionObject:AddViewModelInstance ``

## `` MVVMViewModelCollectionObject:FindFirstViewModelInstanceOfType ``

Находит модель просмотра заданного типа.
Если коллекция содержит несколько экземпляров одного и того же типа, будет возвращён первый найденный экземпляр.

Результат — `` UMVVMViewModelBase* ``.

Категория — Viewmodel.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewModelClass `` | `` TSubclassOf<UMVVMViewModelBase> `` | out, reference, const | — |

`` /Script/ModelViewViewModel.MVVMViewModelCollectionObject:FindFirstViewModelInstanceOfType ``

## `` MVVMViewModelCollectionObject:FindViewModelInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` UMVVMViewModelBase* ``.

Категория — Viewmodel.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FMVVMViewModelContext `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelCollectionObject:FindViewModelInstance ``

## `` MVVMViewModelCollectionObject:RemoveAllViewModelInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Viewmodel.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewModel `` | `` UMVVMViewModelBase* `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelCollectionObject:RemoveAllViewModelInstance ``

## `` MVVMViewModelCollectionObject:RemoveViewModel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Viewmodel.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Context `` | `` FMVVMViewModelContext `` | — | — |

`` /Script/ModelViewViewModel.MVVMViewModelCollectionObject:RemoveViewModel ``

## `` MVVMViewModelContextResolver:K2_CreateInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` TScriptInterface<INotifyFieldValueChanged> ``.

Категория — Viewmodel.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ExpectedType `` | `` UClass* `` | const | — |
| `` UserWidget `` | `` UUserWidget* `` | const | — |

`` /Script/ModelViewViewModel.MVVMViewModelContextResolver:K2_CreateInstance ``

## `` MVVMViewModelContextResolver:K2_DestroyInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Viewmodel.

Флаги — RequiredAPI, Event, Public, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ViewModel `` | `` UObject* `` | — | — |
| `` View `` | `` UMVVMView* `` | const | — |

`` /Script/ModelViewViewModel.MVVMViewModelContextResolver:K2_DestroyInstance ``

