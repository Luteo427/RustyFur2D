# Записи 1056001–1057000

[По модулям](README.md) · [Предыдущий том](symbols-1056.md) · [Следующий том](symbols-1058.md)

<a id="sym-1056001"></a>

## SHomeScreen::OnTabForegrounded

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 575 · function

```
void SHomeScreen::OnTabForegrounded(TSharedPtr<SDockTab> NewForegroundTab,TSharedPtr<SDockTab> BackgroundTab)
```

AST · строки 575–594

```
578 Если (!NewForegroundTab.IsValid())
580   Вызывает StopInternetConnectionTickCheck()
581   Завершает вызов без значения
586 Если (NewForegroundTab->GetContent() == AsShared())
588   Вызывает StartInternetConnectionTickCheck()
590 Иначе
592   Вызывает StopInternetConnectionTickCheck()
```

<a id="sym-1056002"></a>

## SHomeScreen::OnCreateProjectDialog

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 596 · function

```
FReply SHomeScreen::OnCreateProjectDialog(bool bInAllowProjectOpening,bool bInAllowProjectCreation)
```

AST · строки 596–614

```
598 Объявляет — FHomeScreenInteractionAnalyticsParam AnalyticsParam;
600 Записывает в AnalyticsParam.HomeScreenElement значение bInAllowProjectCreation ? EHomeScreenElement::CreateNewProjectButton : EHomeScreenElement::OpenProjectButton
604 Записывает в AnalyticsParam.InteractionType значение EHomeScreenInteractionType::Click
605 Записывает в AnalyticsParam.LoadAtStartup значение AutoLoadProjectComboBoxSelection
606 Записывает в AnalyticsParam.ActiveSection значение MainHomeSelection
607 Записывает в AnalyticsParam.bHasProjectsOnMachine значение bHasProjectsOnMachine
609 Вызывает FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(AnalyticsParam)
611 Вызывает IMainFrameModule::Get().ShowProjectBrowser(bInAllowProjectOpening, bInAllowProjectCreation)
613 Возвращает FReply::Handled()
```

<a id="sym-1056003"></a>

## SHomeScreen::OnLinkClicked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 616 · function

```
FReply SHomeScreen::OnLinkClicked(TAttribute<FString> InURL,const EHomeScreenElement InElement) const
```

AST · строки 616–624

```
618 Объявляет — const FString URL = InURL.Get();
619 Если (!URL.IsEmpty())
621   Возвращает OnLinkClicked(URL, InElement)
623 Возвращает FReply::Handled()
```

<a id="sym-1056004"></a>

## SHomeScreen::OnLinkClicked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 626 · function

```
FReply SHomeScreen::OnLinkClicked(FString InURL,const EHomeScreenElement InElement) const
```

AST · строки 626–639

```
628 Объявляет — FHomeScreenInteractionAnalyticsParam AnalyticsParam;
629 Записывает в AnalyticsParam.HomeScreenElement значение InElement
630 Записывает в AnalyticsParam.InteractionType значение EHomeScreenInteractionType::Click
631 Записывает в AnalyticsParam.LoadAtStartup значение AutoLoadProjectComboBoxSelection
632 Записывает в AnalyticsParam.ActiveSection значение MainHomeSelection
633 Записывает в AnalyticsParam.bHasProjectsOnMachine значение bHasProjectsOnMachine
634 Записывает в AnalyticsParam.DestinationURL значение InURL
635 Вызывает FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(AnalyticsParam)
637 Вызывает FPlatformProcess::LaunchURL(*InURL, nullptr, nullptr)
638 Возвращает FReply::Handled()
```

<a id="sym-1056005"></a>

## SHomeScreen::OnWebLinkClicked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 641 · function

```
void SHomeScreen::OnWebLinkClicked(FString InURL) const
```

Передаёт управление OnLinkClicked с аргументами InURL, EHomeScreenElement::WebLinkButton. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает OnLinkClicked(InURL, EHomeScreenElement::WebLinkButton)
```

<a id="sym-1056006"></a>

## SHomeScreen::IsMainHomeSectionChecked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 646 · function

```
ECheckBoxState SHomeScreen::IsMainHomeSectionChecked(EMainSectionMenu InMainHomeSelection) const
```

AST · строки 646–649

```
648 Возвращает MainHomeSelection == InMainHomeSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1056007"></a>

## SHomeScreen::OnMainHomeSectionChanged

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 651 · function

```
void SHomeScreen::OnMainHomeSectionChanged(ECheckBoxState InCheckBoxState,EMainSectionMenu InMainHomeSelection,bool bSkipAnalytics)
```

AST · строки 651–690

```
654 Если (!SectionLinks.Contains(InMainHomeSelection))
656   Завершает вызов без значения
659 Записывает в MainHomeSelection значение InMainHomeSelection
661 Если (!bSkipAnalytics)
663   Объявляет — FHomeScreenInteractionAnalyticsParam AnalyticsParam;
664   Записывает в AnalyticsParam.HomeScreenElement значение EHomeScreenElement::SectionButton
665   Записывает в AnalyticsParam.InteractionType значение EHomeScreenInteractionType::Click
666   Записывает в AnalyticsParam.LoadAtStartup значение AutoLoadProjectComboBoxSelection
667   Записывает в AnalyticsParam.ActiveSection значение MainHomeSelection
668   Записывает в AnalyticsParam.bHasProjectsOnMachine значение bHasProjectsOnMachine
669   Вызывает FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(AnalyticsParam)
672 Объявляет — const FHomeScreenSectionLink& CurrentRequestedLink = SectionLinks[InMainHomeSelection];
673 Объявляет — const FString BaseURL = CurrentRequestedLink.BeforeLocaleURL;
676 Объявляет — const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName();
677 Объявляет — FString EndURL = CurrentRequestedLink.AfterLocaleURL;
679 Если (!bHasProjectsOnMachine && !CurrentRequestedLink.AfterLocaleNoProjectURL.IsEmpty())
681   Записывает в EndURL значение CurrentRequestedLink.AfterLocaleNoProjectURL
684 Объявляет — const FString FinalURL = BaseURL / FullLocale / EndURL;
686 Если (WebBrowser.IsValid())
688   Вызывает WebBrowser->LoadURL(FinalURL)
```

<a id="sym-1056008"></a>

## SHomeScreen::OnLoadAtStartupSettingChanged

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 692 · function

```
void SHomeScreen::OnLoadAtStartupSettingChanged(EAutoLoadProject InAutoLoadOption)
```

AST · строки 692–703

```
694 Записывает в AutoLoadProjectComboBoxSelection значение InAutoLoadOption
696 Объявляет — FHomeScreenInteractionAnalyticsParam AnalyticsParam;
697 Записывает в AnalyticsParam.HomeScreenElement значение EHomeScreenElement::LoadAtStartup
698 Записывает в AnalyticsParam.InteractionType значение EHomeScreenInteractionType::Click
699 Записывает в AnalyticsParam.LoadAtStartup значение AutoLoadProjectComboBoxSelection
700 Записывает в AnalyticsParam.ActiveSection значение MainHomeSelection
701 Записывает в AnalyticsParam.bHasProjectsOnMachine значение bHasProjectsOnMachine
702 Вызывает FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(AnalyticsParam)
```

<a id="sym-1056009"></a>

## SHomeScreen::OnAutoLoadOptionChanged

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 705 · function

```
FReply SHomeScreen::OnAutoLoadOptionChanged(EAutoLoadProject InAutoLoadOption)
```

AST · строки 705–727

```
707 Если (AutoLoadProjectComboBoxSelection == InAutoLoadOption)
709   Возвращает FReply::Handled()
715 Если (OnGetStartupSettingDelegate.IsBound())
717   Объявляет — const FHomeScreenLoadAtStartupSetting& LoadAtStartupSetting = OnGetStartupSettingDelegate.Execute();
718   Вызывает LoadAtStartupSetting.SetOnLoadAtStartup(InAutoLoadOption == EAutoLoadProject::LastProject)
721 Если (TSharedPtr<SWidget> ComboButtonMenu = ComboButtonMenuWeak.Pin())
723   Вызывает FSlateApplication::Get().DismissMenuByWidget(ComboButtonMenu.ToSharedRef())
726 Возвращает FReply::Handled()
```

<a id="sym-1056010"></a>

## SHomeScreen::IsAutoLoadOptionCheckVisible

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 729 · function

```
EVisibility SHomeScreen::IsAutoLoadOptionCheckVisible(EAutoLoadProject InAutoLoadOption) const
```

AST · строки 729–732

```
731 Возвращает AutoLoadProjectComboBoxSelection == InAutoLoadOption ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1056011"></a>

## SHomeScreen::IsCheckBoxCheckedOrHovered

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 734 · function

```
bool SHomeScreen::IsCheckBoxCheckedOrHovered(const TSharedPtr<SCheckBox> InCheckBox) const
```

AST · строки 734–737

```
736 Возвращает InCheckBox.IsValid() ? InCheckBox->IsHovered() || InCheckBox->IsChecked() : false
```

<a id="sym-1056012"></a>

## SHomeScreen::GetMainSectionCheckBoxColor

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 739 · function

```
FSlateColor SHomeScreen::GetMainSectionCheckBoxColor(const TSharedPtr<SCheckBox> InCheckBox) const
```

AST · строки 739–742

```
741 Возвращает IsCheckBoxCheckedOrHovered(InCheckBox) ? FLinearColor::White : FLinearColor(1.f, 1.f, 1.f, 0.65f)
```

<a id="sym-1056013"></a>

## SHomeScreen::GetResourceAndSocialMediaButtonColor

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 744 · function

```
FSlateColor SHomeScreen::GetResourceAndSocialMediaButtonColor(const TSharedPtr<SButton> InButton) const
```

AST · строки 744–752

```
746 Если (InButton.IsValid() && InButton->IsHovered())
748   Возвращает FLinearColor::White
751 Возвращает FLinearColor(1.f, 1.f, 1.f, 0.65f)
```

<a id="sym-1056014"></a>

## SHomeScreen::CreateMainSectionCheckBox

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 754 · function

```
void SHomeScreen::CreateMainSectionCheckBox(TSharedPtr<SCheckBox> & OutCheckBox,EMainSectionMenu InMainHomeSelection,const FText & InText,const FSlateBrush * InImage)
```

AST · строки 754–786

```
756 Записывает в OutCheckBox значение SNew(SCheckBox) .Visibility_Lambda([this, InMainHomeSelection] () { return SectionLinks.Contains(InMainHomeSelection) ? EVisibility::Visible : EVisibility::Collapsed; }) .IsEnabled(this, &SHomeScreen::IsMainSectionEnabled, InMainHomeSelection) .Style(FAppStyle::Get(), "HomeScreen.MainMenuSectionButton") .IsChecked(this, &SHomeScreen::IsMainHomeSectionChecked, InMainHomeSelection) .OnCheckStateChanged(this, &SHomeScreen::OnMainHomeSectionChanged, InMainHomeSelection, false) .Padding(FMargin(8.f, 2.f))
764 Вызывает OutCheckBox->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SImage) .Image(InImage) .ColorAndOpacity(this, &SHomeScreen::GetMainSectionCheckBoxColor, OutCheckBox) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Text(InText) .ColorAndOpacity(this, &SHomeScreen::GetMainSectionCheckBoxColor, OutCheckBox) ])
```

<a id="sym-1056015"></a>

## SHomeScreen::CreateMainSectionCheckBox::__anone3e505e90402

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 757 · function

```
SHomeScreen::CreateMainSectionCheckBox::__anone3e505e90402()
```

Лямбда AST · строки 757–757

```
757 Захват лямбды — [this, InMainHomeSelection]
757 Возвращает SectionLinks.Contains(InMainHomeSelection) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1056016"></a>

## SHomeScreen::CreateResourceButtons

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 788 · function

```
void SHomeScreen::CreateResourceButtons(TSharedPtr<SButton> & OutButton,TAttribute<FString> InLink,const FText & InText,const FSlateBrush * InImage)
```

AST · строки 788–818

```
790 Вызывает SAssignNew(OutButton, SButton) .IsEnabled(this, &SHomeScreen::IsConnectedToInternet) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ContentPadding(FMargin(0.f, 2.f)) .OnClicked(this, &SHomeScreen::OnLinkClicked, InLink, EHomeScreenElement::ResourceButton)
796 Вызывает OutButton->SetContent( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SImage) .Image(InImage) .ColorAndOpacity(this, &SHomeScreen::GetResourceAndSocialMediaButtonColor, OutButton) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Text(InText) .ColorAndOpacity(this, &SHomeScreen::GetResourceAndSocialMediaButtonColor, OutButton) ])
```

<a id="sym-1056017"></a>

## SHomeScreen::CreateSocialMediaButtons

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 820 · function

```
void SHomeScreen::CreateSocialMediaButtons(TSharedPtr<SButton> & OutButton,FString InLink,const FSlateBrush * InImage)
```

AST · строки 820–830

```
822 Вызывает SAssignNew(OutButton, SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SHomeScreen::OnLinkClicked, InLink, EHomeScreenElement::SocialLinkButton)
826 Вызывает OutButton->SetContent( SNew(SImage) .Image(InImage) .ColorAndOpacity(this, &SHomeScreen::GetResourceAndSocialMediaButtonColor, OutButton))
```

<a id="sym-1056018"></a>

## SHomeScreen::CreateWebBrowserWidgetIfNeeded

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 832 · function

```
void SHomeScreen::CreateWebBrowserWidgetIfNeeded()
```

AST · строки 832–919

```
836 Если (WebObject.IsValid())
838   Завершает вызов без значения
841 Записывает в WebObject значение TStrongObjectPtr(NewObject<UHomeScreenWeb>())
842 Вызывает WebObject->OnNavigationChanged().AddSP(this, &SHomeScreen::OnNavigateToSection)
843 Вызывает WebObject->OnTutorialProjectRequested().AddSP(this, &SHomeScreen::OnOpenGettingStartedProject)
844 Вызывает WebObject->OnOpenLink().AddSP(this, &SHomeScreen::OnWebLinkClicked)
846 Объявляет — IWebBrowserModule& WebBrowserModule = IWebBrowserModule::Get();
847 Если (!IWebBrowserModule::IsAvailable() || !WebBrowserModule.IsWebModuleAvailable())
849   Вызывает WebBrowserContainer->SetContent( SNew(STextBlock) .Text(LOCTEXT("WebBrowserModuleNotAvailable", "Failed to load the web browser module, can't display web content!")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Justification(ETextJustify::Center) )
855   Завершает вызов без значения
858 Объявляет — IWebBrowserSingleton* WebBrowserSingleton = WebBrowserModule.GetSingleton();
860 Объявляет — FCreateBrowserWindowSettings WindowSettings;
861 Записывает в WindowSettings.bUseTransparency значение true
862 Объявляет — TSharedPtr<IWebBrowserWindow> WebBrowserWindow = WebBrowserSingleton->CreateBrowserWindow(WindowSettings);
863 Если (!WebBrowserWindow.IsValid())
865   Вызывает WebBrowserContainer->SetContent( SNew(STextBlock) .Text(LOCTEXT("WebBrowserWindowCreationIssue", "Failed to create the web browser window, can't display web content!")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Justification(ETextJustify::Center) )
871   Завершает вызов без значения
874 Ветка препроцессора — #if !UE_BUILD_SHIPPING
875   Вызывает WebBrowserSingleton->SetDevToolsShortcutEnabled(true)
876   Вызывает WebBrowserWindow->OnCreateWindow().BindSPLambda(this, [](const TWeakPtr<IWebBrowserWindow>& InNewBrowserWindowWeak, const TWeakPtr<IWebBrowserPopupFeatures>& PopupFeatures) { if (const TSharedPtr<IWebBrowserWindow> NewBrowserWindow = InNewBrowserWindowWeak.Pin()) { // Initialize a dialog auto DialogMainWindow = SNew(SWindow) .Title(FText::FromString(TEXT("Chrome Debugging Tools"))) .ClientSize(FVector2D(700, 700)) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SWebBrowser, NewBrowserWindow.ToSharedRef()) ] ]; FSlateApplication::Get().AddWindow(DialogMainWindow); return true; } return false; })
903 Вызывает SAssignNew(WebBrowser, SWebBrowser, WebBrowserWindow) .OnLoadStarted(FSimpleDelegate::CreateSPLambda(this, [this]() { WebBrowser->ShowThrobber(); })) .OnLoadError(FSimpleDelegate::CreateSPLambda(this, [this]() { WebBrowser->HideThrobber(); })) .OnLoadCompleted(FSimpleDelegate::CreateSPLambda(this, [this]() { WebBrowser->HideThrobber(); })) .ShowControls(false) .SupportsTransparency(true) .ShowAddressBar(false)
911 Вызывает WebBrowserContainer->SetContent(WebBrowser.ToSharedRef())
913 Объявляет — constexpr bool bIsPermanent = true;
914 Вызывает WebBrowser->BindUObject(TEXT("uebridge"), WebObject.Get(), bIsPermanent)
917 Объявляет — constexpr bool bSkipAnalytics = true;
918 Вызывает OnMainHomeSectionChanged(ECheckBoxState::Checked, MainHomeSelection, bSkipAnalytics)
```

<a id="sym-1056019"></a>

## SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90502

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 877 · function

```
SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90502(const TWeakPtr<IWebBrowserWindow>& InNewBrowserWindowWeak, const TWeakPtr<IWebBrowserPopupFeatures>& PopupFeatures)
```

Лямбда AST · строки 877–900

```
876 Захват лямбды — []
878 Если (const TSharedPtr<IWebBrowserWindow> NewBrowserWindow = InNewBrowserWindowWeak.Pin())
881   Объявляет — auto DialogMainWindow = SNew(SWindow) .Title(FText::FromString(TEXT("Chrome Debugging Tools"))) .ClientSize(FVector2D(700, 700)) .SupportsMaximize(true) .SupportsMinimize(true) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SWebBrowser, NewBrowserWindow.ToSharedRef()) ] ];
896   Вызывает FSlateApplication::Get().AddWindow(DialogMainWindow)
897   Возвращает true
899 Возвращает false
```

<a id="sym-1056020"></a>

## SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90602

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 904 · function

```
SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90602()
```

Лямбда AST · строки 904–904

```
904 Захват лямбды — [this]
904 Вызывает WebBrowser->ShowThrobber()
```

<a id="sym-1056021"></a>

## SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90702

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 905 · function

```
SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90702()
```

Лямбда AST · строки 905–905

```
905 Захват лямбды — [this]
905 Вызывает WebBrowser->HideThrobber()
```

<a id="sym-1056022"></a>

## SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90802

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 906 · function

```
SHomeScreen::CreateWebBrowserWidgetIfNeeded::__anone3e505e90802()
```

Лямбда AST · строки 906–906

```
906 Захват лямбды — [this]
906 Вызывает WebBrowser->HideThrobber()
```

<a id="sym-1056023"></a>

## SHomeScreen::CreateComboButtonMenuContentWidget

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 921 · function

```
TSharedRef<SWidget> SHomeScreen::CreateComboButtonMenuContentWidget()
```

AST · строки 921–937

```
923 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
924 Если (ToolMenus->IsMenuRegistered("HomeScreenComboButtonMenu"))
926   Объявляет — FToolMenuContext HomeScreenComboContext;
928   Объявляет — UHomeScreenContext* HomeScreenContextObject = NewObject<UHomeScreenContext>();
929   Записывает в HomeScreenContextObject->HomeScreen значение SharedThis(this)
931   Вызывает HomeScreenComboContext.AddObject(HomeScreenContextObject)
932   Объявляет — TSharedRef<SWidget> ComboButtonMenuRef = ToolMenus->GenerateWidget("HomeScreenComboButtonMenu", HomeScreenComboContext);
933   Записывает в ComboButtonMenuWeak значение ComboButtonMenuRef
934   Возвращает ComboButtonMenuRef
936 Возвращает SNullWidget::NullWidget
```

<a id="sym-1056024"></a>

## SHomeScreen::CheckInternetConnection

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 939 · function

```
void SHomeScreen::CheckInternetConnection()
```

AST · строки 939–967

```
942 Если (HttpRetryRequest.IsValid())
944   Завершает вызов без значения
947 Записывает в bIsRequestFinished значение false
949 Записывает в HttpRetryRequest значение HttpRetryManager->CreateRequest( FHttpRetrySystem::FRetryLimitCountSetting(3), FHttpRetrySystem::FRetryTimeoutRelativeSecondsSetting(3), FHttpRetrySystem::FRetryResponseCodes(), FHttpRetrySystem::FRetryVerbs(), FHttpRetrySystem::FRetryDomainsPtr())
956 Вызывает HttpRetryRequest->SetURL(TEXT("https://www.google.com/generate_204"))
957 Вызывает HttpRetryRequest->SetVerb("GET")
959 Вызывает HttpRetryRequest->OnProcessRequestComplete().BindLambda([this](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful) { bIsRequestFinished = true; bIsConnected = bWasSuccessful; HttpRetryRequest.Reset(); })
966 Вызывает HttpRetryRequest->ProcessRequest()
```

<a id="sym-1056025"></a>

## SHomeScreen::CheckInternetConnection::__anone3e505e90902

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 960 · function

```
SHomeScreen::CheckInternetConnection::__anone3e505e90902(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bWasSuccessful)
```

Лямбда AST · строки 960–964

```
959 Захват лямбды — [this]
961 Записывает в bIsRequestFinished значение true
962 Записывает в bIsConnected значение bWasSuccessful
963 Вызывает HttpRetryRequest.Reset()
```

<a id="sym-1056026"></a>

## SHomeScreen::IsConnectedToInternet

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 969 · function

```
bool SHomeScreen::IsConnectedToInternet() const
```

AST · строки 969–972

```
971 Возвращает bIsConnected
```

<a id="sym-1056027"></a>

## SHomeScreen::IsMainSectionEnabled

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 974 · function

```
bool SHomeScreen::IsMainSectionEnabled(EMainSectionMenu InHomeSection) const
```

AST · строки 974–977

```
976 Возвращает IsConnectedToInternet() || InHomeSection == EMainSectionMenu::Home
```

<a id="sym-1056028"></a>

## SHomeScreen::GetNoInternetIconIndex

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 979 · function

```
int32 SHomeScreen::GetNoInternetIconIndex() const
```

AST · строки 979–982

```
981 Возвращает bIsRequestFinished? 0 /** No Internet */ : 1 /** Retrying */
```

<a id="sym-1056029"></a>

## SHomeScreen::OnNavigateToSection

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 984 · function

```
void SHomeScreen::OnNavigateToSection(EMainSectionMenu InSectionToNavigate)
```

Передаёт управление OnMainHomeSectionChanged с аргументами ECheckBoxState::Checked, InSectionToNavigate. Сам вызов записан как отдельная инструкция.

AST · строки 984–987

```
986 Вызывает OnMainHomeSectionChanged(ECheckBoxState::Checked, InSectionToNavigate)
```

<a id="sym-1056030"></a>

## SHomeScreen::OnOpenGettingStartedProject

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 989 · function

```
void SHomeScreen::OnOpenGettingStartedProject()
```

AST · строки 989–1093

```
991 Объявляет — FHomeScreenInteractionAnalyticsParam AnalyticsParam;
992 Записывает в AnalyticsParam.HomeScreenElement значение EHomeScreenElement::CreateStartupProjectButton
993 Записывает в AnalyticsParam.InteractionType значение EHomeScreenInteractionType::Click
994 Записывает в AnalyticsParam.LoadAtStartup значение AutoLoadProjectComboBoxSelection
995 Записывает в AnalyticsParam.ActiveSection значение MainHomeSelection
996 Записывает в AnalyticsParam.bHasProjectsOnMachine значение bHasProjectsOnMachine
997 Вызывает FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(AnalyticsParam)
999 Объявляет — FString TemplateRootFolders = FPaths::RootDir() + TEXT("Templates");
1000 Объявляет — FString UEIntroRootFolder = TemplateRootFolders / TEXT("TP_UEIntro_BP");
1001 Объявляет — const FString SearchString = UEIntroRootFolder / TEXT("*.") + FProjectDescriptor::GetExtension();
1002 Объявляет — TArray<FString> FoundProjectFiles;
1003 Вызывает IFileManager::Get().FindFiles(FoundProjectFiles, *SearchString, /*Files=*/true, /*Directories=*/false)
1006 Если (FoundProjectFiles.Num() != 1)
1008   Завершает вызов без значения
1011 Объявляет — const FString TemplateProjectPath = UEIntroRootFolder / FoundProjectFiles[0];
1012 Объявляет — const FString DesiredProjectName = TEXT("UEIntroProject");
1015 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1016 Если (!DesktopPlatform)
1018   Завершает вызов без значения
1021 Объявляет — FString DefaultProjectFolder = DesktopPlatform->GetDefaultProjectCreationPath();
1024 Объявляет — FString ProjectName = DesiredProjectName;
1025 Объявляет — FString NewProjectFolder = FPaths::Combine(DefaultProjectFolder, ProjectName);
1026 Объявляет — int32 Counter = 1;
1027 Объявляет — constexpr int32 MaxTries = 1000;
1029 Цикл с условием — while (FPaths::DirectoryExists(NewProjectFolder))
1031   Записывает в ProjectName значение FString::Printf(TEXT("%s_%d"), *DesiredProjectName, Counter++)
1032   Записывает в NewProjectFolder значение FPaths::Combine(DefaultProjectFolder, ProjectName)
1033   Если (Counter > MaxTries)
1035     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("TooManyTriesToFindAUniqueName", "Something went wrong when trying to find a unique name for the tutorial project.\nCheck your folder containing the projects and clean that up of unneeded tutorial projects."))
1036     Завершает вызов без значения
1040 Объявляет — const FString ProjectPath = DefaultProjectFolder;
1041 Объявляет — const FString Filename = ProjectName + TEXT(".") + FProjectDescriptor::GetExtension();
1042 Объявляет — FString ProjectFilename = FPaths::Combine(*ProjectPath, *ProjectName, *Filename);
1043 Вызывает FPaths::MakePlatformFilename(ProjectFilename)
1045 Объявляет — FText FailReason, FailLog;
1046 Объявляет — FProjectInformation ProjectInfo;
1047 Записывает в ProjectInfo.TemplateCategory значение TEXT("Game")
1048 Записывает в ProjectInfo.TemplateFile значение TemplateProjectPath
1049 Записывает в ProjectInfo.ProjectFilename значение ProjectFilename
1051 Если (!FGameProjectGenerationModule::Get().CreateProject(ProjectInfo, FailReason, FailLog))
1053   Вызывает SOutputLogDialog::Open(LOCTEXT("CreateProject", "Create Project"), FailReason, FailLog, FText::GetEmpty())
1054   Завершает вызов без значения
1058 Объявляет — FString CreatedProjectPath = FPaths::GetPath(FPaths::GetPath(ProjectFilename));
1061 Если (CreatedProjectPath.EndsWith(":"))
1063   Вызывает CreatedProjectPath.AppendChar('/')
1066 Объявляет — UEditorSettings* Settings = GetMutableDefault<UEditorSettings>();
1067 Вызывает Settings->CreatedProjectPaths.Remove(CreatedProjectPath)
1068 Вызывает Settings->CreatedProjectPaths.Insert(CreatedProjectPath, 0)
1069 Вызывает Settings->PostEditChange()
1072 Объявляет — FText FailReasonOpen;
1073 Если (FGameProjectGenerationModule::Get().OpenProject(ProjectFilename, FailReasonOpen))
1077   Если (FApp::HasProjectName())
1079     Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
1081     Если (ContainingWindow.IsValid())
1083       Вызывает ContainingWindow->RequestDestroyWindow()
1087 Иначе
1089   Объявляет — FString ErrorString = FailReasonOpen.ToString();
1090   Вызывает UE_LOGF(LogTemp, Log, "%ls", *ErrorString)
1091   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailReasonOpen)
```

<a id="sym-1056031"></a>

## SHomeScreen::GetAutoLoadProjectComboBoxLabelText

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1095 · function

```
FText SHomeScreen::GetAutoLoadProjectComboBoxLabelText() const
```

AST · строки 1095–1098

```
1097 Возвращает AutoLoadProjectComboBoxSelection == EAutoLoadProject::HomeScreen ? LOCTEXT("HomeScreenComboHomePanel", "Home Panel") : LOCTEXT("HomeScreenComboMostRecentProject", "Most Recent Project")
```

<a id="sym-1056032"></a>

## SHomeScreen::OnInternetConnectionRetried

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1100 · function

```
FReply SHomeScreen::OnInternetConnectionRetried()
```

AST · строки 1100–1104

```
1102 Вызывает CheckInternetConnection()
1103 Возвращает FReply::Handled()
```

<a id="sym-1056033"></a>

## SHomeScreen::HasAlreadyLatestEngineProject

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1106 · function

```
bool SHomeScreen::HasAlreadyLatestEngineProject() const
```

AST · строки 1106–1169

```
1108 Объявляет — IDesktopPlatform* DesktopPlatformModule = FDesktopPlatformModule::Get();
1109 Если (!DesktopPlatformModule)
1111   Возвращает false
1115 Объявляет — TMap<FString, FString> EngineInstallations;
1116 Вызывает DesktopPlatformModule->EnumerateEngineInstallations(EngineInstallations)
1118 Цикл — for (TMap<FString, FString>::TConstIterator Iter(EngineInstallations); Iter; ++Iter)
1120   Объявляет — TArray<FString> ProjectFiles;
1122   Если (DesktopPlatformModule->EnumerateProjectsKnownByEngine(Iter.Key(), false, ProjectFiles))
1124     Объявляет — FString RootDir;
1125     Если (DesktopPlatformModule->GetEngineRootDirFromIdentifier(Iter.Key(), RootDir))
1128       Перебор — for (const FString& Project : ProjectFiles)
1130         Объявляет — const FString ProjectFilename = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*Project);
1131         Если (!FPaths::FileExists(ProjectFilename) || ProjectFilename.Contains(RootDir))
1133           Переходит к следующей итерации — continue;
1136         Объявляет — FString Identifier;
1137         Вызывает DesktopPlatformModule->GetEngineIdentifierForProject(ProjectFilename, Identifier)
1139         Объявляет — FEngineVersion ProjectEngineVersion;
1141         Если (DesktopPlatformModule->IsStockEngineRelease(Identifier))
1143           Вызывает DesktopPlatformModule->TryParseStockEngineVersion(Identifier, ProjectEngineVersion)
1146         Если (ProjectEngineVersion.IsEmpty())
1148           Объявляет — FString RootProjectDir;
1149           Вызывает DesktopPlatformModule->GetEngineRootDirFromIdentifier(Identifier, RootProjectDir)
1150           Если (!DesktopPlatformModule->TryGetEngineVersion(RootProjectDir, ProjectEngineVersion))
1152             Переходит к следующей итерации — continue;
1156         Объявляет — const FString EngineVersionString = FEngineVersion::Current().ToString(EVersionComponent::Minor);
1157         Объявляет — const FString ProjectEngineVersionString = ProjectEngineVersion.ToString(EVersionComponent::Minor);
1159         Если (EngineVersionString == ProjectEngineVersionString)
1161           Возвращает true
1168 Возвращает false
```

<a id="sym-1056034"></a>

## SHomeScreen::StartInternetConnectionTickCheck

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1171 · function

```
void SHomeScreen::StartInternetConnectionTickCheck()
```

AST · строки 1171–1201

```
1173 Если (GEditor && GEditor->IsTimerManagerValid() && !CheckInternetConnectionTimerHandle.IsValid())
1175   Объявляет — constexpr float TimerManagerCallRate = 5.f;
1176   Объявляет — constexpr bool bLoop = true;
1178   Вызывает GEditor->GetTimerManager()->SetTimer( CheckInternetConnectionTimerHandle, FTimerDelegate::CreateSPLambda(this, [this]() { if (bIsRequestFinished) { if (bIsConnected || bForceRetry) { bForceRetry = false; TimerManagerCountOnceDisconnected = 0; CheckInternetConnection(); } else { // When disconnected retry connection less times than when you are connected TimerManagerCountOnceDisconnected += 1; bForceRetry = TimerManagerCountOnceDisconnected == MaxTimerManagerCountOnceDisconnectedBeforeRetry; } } }), TimerManagerCallRate, bLoop)
```

<a id="sym-1056035"></a>

## SHomeScreen::StartInternetConnectionTickCheck::__anone3e505e90a02

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1181 · function

```
SHomeScreen::StartInternetConnectionTickCheck::__anone3e505e90a02()
```

Лямбда AST · строки 1181–1197

```
1180 Захват лямбды — [this]
1182 Если (bIsRequestFinished)
1184   Если (bIsConnected || bForceRetry)
1186     Записывает в bForceRetry значение false
1187     Записывает в TimerManagerCountOnceDisconnected значение 0
1188     Вызывает CheckInternetConnection()
1190   Иначе
1193     Обновляет TimerManagerCountOnceDisconnected операцией += с 1
1194     Записывает в bForceRetry значение TimerManagerCountOnceDisconnected == MaxTimerManagerCountOnceDisconnectedBeforeRetry
```

<a id="sym-1056036"></a>

## SHomeScreen::StopInternetConnectionTickCheck

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1203 · function

```
void SHomeScreen::StopInternetConnectionTickCheck()
```

AST · строки 1203–1210

```
1205 Если (GEditor && GEditor->IsTimerManagerValid() && CheckInternetConnectionTimerHandle.IsValid())
1207   Вызывает GEditor->GetTimerManager()->ClearTimer(CheckInternetConnectionTimerHandle)
1208   Вызывает CheckInternetConnectionTimerHandle.Invalidate()
```

<a id="sym-1056037"></a>

## SHomeScreen::RegisterOnDestructedAnalyticEvent

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1212 · function

```
void SHomeScreen::RegisterOnDestructedAnalyticEvent()
```

AST · строки 1212–1242

```
1214 Если (FEngineAnalytics::IsAvailable())
1216   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
1217   Объявляет — bool bIsRequestingMainFrameControl = false;
1219   Объявляет — const TArray<IEditorMainFrameProvider*> MainFrameProviders = IModularFeatures::Get().GetModularFeatureImplementations<IEditorMainFrameProvider>(IEditorMainFrameProvider::GetModularFeatureName());
1220   Перебор — for (const IEditorMainFrameProvider* Provider : MainFrameProviders)
1225     Если (Provider && Provider->IsRequestingMainFrameControl())
1227       Записывает в bIsRequestingMainFrameControl значение true
1228       Выходит из ближайшего цикла или switch — break;
1233   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ClosedWithoutProject"), bIsRequestingMainFrameControl))
1236   Объявляет — static const UEnum* MainSectionEnum = StaticEnum<EMainSectionMenu>();
1237   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("LastSection"), MainSectionEnum->GetNameByValue((int64)MainHomeSelection)))
1240   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.HomeScreen.Destroyed"), Attributes)
```

<a id="sym-1056038"></a>

## __anone3e505e90b02

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1246 · function

```
__anone3e505e90b02
```

Лямбда AST · строки 1246–1345

```
1246 Захват лямбды — []
1247 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); static const FName LoadStartupComboButtonName("HomeScreenComboButtonMenu"); UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(LoadStartupComboButtonName); FToolMenuSection& Section = Menu->AddSection("StartupSection"); Section.AddDynamicEntry( TEXT("HomeTabDynamic"), FNewToolMenuSectionDelegate::CreateLambda([] (FToolMenuSection& InSection) { if (UHomeScreenContext* Context = InSection.FindContext<UHomeScreenContext>()) { if (const TSharedPtr<SHomeScreen> HomeScreen = Context->HomeScreen.Pin()) { const TSharedRef<SHomeScreen> HomeScreenRef = HomeScreen.ToSharedRef(); TSharedRef<SButton> HomeTabWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.ComboButton.MenuButton") .ContentPadding(FMargin(12.f, 10.f)) .OnClicked(HomeScreenRef, &SHomeScreen::OnAutoLoadOptionChanged, EAutoLoadProject::HomeScreen) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Check")) .Visibility(HomeScreenRef, &SHomeScreen::IsAutoLoadOptionCheckVisible, EAutoLoadProject::HomeScreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("HomeScreenHomePanel", "Home Panel")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .ColorAndOpacity(FStyleColors::White) ] ]; InSection.AddEntry(FToolMenuEntry::InitWidget( TEXT("HomeTab"), SNew(SBox).Padding(8.f, 0.f, 8.f, 4.f)[HomeTabWidget], FText::GetEmpty())); } } }) ); Section.AddDynamicEntry( TEXT("MostRecentProjectDynamic"), FNewToolMenuSectionDelegate::CreateLambda([] (FToolMenuSection& InSection) { if (UHomeScreenContext* Context = InSection.FindContext<UHomeScreenContext>()) { if (const TSharedPtr<SHomeScreen> HomeScreen = Context->HomeScreen.Pin()) { const TSharedRef<SHomeScreen> HomeScreenRef = HomeScreen.ToSharedRef(); TSharedRef<SButton> MostRecentProjectWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.ComboButton.MenuButton") .ContentPadding(FMargin(12.f, 10.f)) .OnClicked(HomeScreenRef, &SHomeScreen::OnAutoLoadOptionChanged, EAutoLoadProject::LastProject) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Check")) .Visibility(HomeScreenRef, &SHomeScreen::IsAutoLoadOptionCheckVisible, EAutoLoadProject::LastProject) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("HomeScreenMostRecentProject", "Most Recent Project")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .ColorAndOpacity(FStyleColors::White) ] ]; InSection.AddEntry(FToolMenuEntry::InitWidget( TEXT("MostRecentProject"), SNew(SBox).Padding(8.f, 0.f)[MostRecentProjectWidget], FText::GetEmpty())); } } }) ); }))
```

<a id="sym-1056039"></a>

## __anone3e505e90b02::__anone3e505e90c02

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1248 · function

```
__anone3e505e90b02::__anone3e505e90c02()
```

Лямбда AST · строки 1248–1344

```
1247 Захват лямбды — []
1249 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
1250 Объявляет — static const FName LoadStartupComboButtonName("HomeScreenComboButtonMenu");
1251 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(LoadStartupComboButtonName);
1252 Объявляет — FToolMenuSection& Section = Menu->AddSection("StartupSection");
1254 Вызывает Section.AddDynamicEntry( TEXT("HomeTabDynamic"), FNewToolMenuSectionDelegate::CreateLambda([] (FToolMenuSection& InSection) { if (UHomeScreenContext* Context = InSection.FindContext<UHomeScreenContext>()) { if (const TSharedPtr<SHomeScreen> HomeScreen = Context->HomeScreen.Pin()) { const TSharedRef<SHomeScreen> HomeScreenRef = HomeScreen.ToSharedRef(); TSharedRef<SButton> HomeTabWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.ComboButton.MenuButton") .ContentPadding(FMargin(12.f, 10.f)) .OnClicked(HomeScreenRef, &SHomeScreen::OnAutoLoadOptionChanged, EAutoLoadProject::HomeScreen) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Check")) .Visibility(HomeScreenRef, &SHomeScreen::IsAutoLoadOptionCheckVisible, EAutoLoadProject::HomeScreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("HomeScreenHomePanel", "Home Panel")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .ColorAndOpacity(FStyleColors::White) ] ]; InSection.AddEntry(FToolMenuEntry::InitWidget( TEXT("HomeTab"), SNew(SBox).Padding(8.f, 0.f, 8.f, 4.f)[HomeTabWidget], FText::GetEmpty())); } } }) )
1300 Вызывает Section.AddDynamicEntry( TEXT("MostRecentProjectDynamic"), FNewToolMenuSectionDelegate::CreateLambda([] (FToolMenuSection& InSection) { if (UHomeScreenContext* Context = InSection.FindContext<UHomeScreenContext>()) { if (const TSharedPtr<SHomeScreen> HomeScreen = Context->HomeScreen.Pin()) { const TSharedRef<SHomeScreen> HomeScreenRef = HomeScreen.ToSharedRef(); TSharedRef<SButton> MostRecentProjectWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.ComboButton.MenuButton") .ContentPadding(FMargin(12.f, 10.f)) .OnClicked(HomeScreenRef, &SHomeScreen::OnAutoLoadOptionChanged, EAutoLoadProject::LastProject) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Check")) .Visibility(HomeScreenRef, &SHomeScreen::IsAutoLoadOptionCheckVisible, EAutoLoadProject::LastProject) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("HomeScreenMostRecentProject", "Most Recent Project")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .ColorAndOpacity(FStyleColors::White) ] ]; InSection.AddEntry(FToolMenuEntry::InitWidget( TEXT("MostRecentProject"), SNew(SBox).Padding(8.f, 0.f)[MostRecentProjectWidget], FText::GetEmpty())); } } }) )
```

<a id="sym-1056040"></a>

## __anone3e505e90b02::__anone3e505e90c02::__anone3e505e90d02

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1257 · function

```
__anone3e505e90b02::__anone3e505e90c02::__anone3e505e90d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1257–1296

```
1256 Захват лямбды — []
1258 Если (UHomeScreenContext* Context = InSection.FindContext<UHomeScreenContext>())
1260   Если (const TSharedPtr<SHomeScreen> HomeScreen = Context->HomeScreen.Pin())
1262     Объявляет — const TSharedRef<SHomeScreen> HomeScreenRef = HomeScreen.ToSharedRef();
1264     Объявляет — TSharedRef<SButton> HomeTabWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.ComboButton.MenuButton") .ContentPadding(FMargin(12.f, 10.f)) .OnClicked(HomeScreenRef, &SHomeScreen::OnAutoLoadOptionChanged, EAutoLoadProject::HomeScreen) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Check")) .Visibility(HomeScreenRef, &SHomeScreen::IsAutoLoadOptionCheckVisible, EAutoLoadProject::HomeScreen) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("HomeScreenHomePanel", "Home Panel")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .ColorAndOpacity(FStyleColors::White) ] ];
1290     Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget( TEXT("HomeTab"), SNew(SBox).Padding(8.f, 0.f, 8.f, 4.f)[HomeTabWidget], FText::GetEmpty()))
```

<a id="sym-1056041"></a>

## __anone3e505e90b02::__anone3e505e90c02::__anone3e505e90e02

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 1303 · function

```
__anone3e505e90b02::__anone3e505e90c02::__anone3e505e90e02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1303–1342

```
1302 Захват лямбды — []
1304 Если (UHomeScreenContext* Context = InSection.FindContext<UHomeScreenContext>())
1306   Если (const TSharedPtr<SHomeScreen> HomeScreen = Context->HomeScreen.Pin())
1308     Объявляет — const TSharedRef<SHomeScreen> HomeScreenRef = HomeScreen.ToSharedRef();
1310     Объявляет — TSharedRef<SButton> MostRecentProjectWidget = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.ComboButton.MenuButton") .ContentPadding(FMargin(12.f, 10.f)) .OnClicked(HomeScreenRef, &SHomeScreen::OnAutoLoadOptionChanged, EAutoLoadProject::LastProject) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Check")) .Visibility(HomeScreenRef, &SHomeScreen::IsAutoLoadOptionCheckVisible, EAutoLoadProject::LastProject) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("HomeScreenMostRecentProject", "Most Recent Project")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .ColorAndOpacity(FStyleColors::White) ] ];
1336     Вызывает InSection.AddEntry(FToolMenuEntry::InitWidget( TEXT("MostRecentProject"), SNew(SBox).Padding(8.f, 0.f)[MostRecentProjectWidget], FText::GetEmpty()))
```

<a id="sym-1056042"></a>

## SHomeScreen::SLATE_BEGIN_ARGS

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 29 · function

```
SHomeScreen::SLATE_BEGIN_ARGS(SHomeScreen)
```

AST · строки 29–36

```
30 Инициализирует — : _ResourceCommunityEntries() , _SectionLinks() , _AlwaysShowRecentList(false) , _RecentProjectList(SNullWidget::NullWidget) , _UnrealLogoBrush(nullptr) , _OnGetStartupSetting()
36 Пустое тело функции.
```

<a id="sym-1056043"></a>

## SHomeScreen::SLATE_ARGUMENT

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 37 · prototype

```
SHomeScreen::SLATE_ARGUMENT(TArray<FHomeScreenResourceCommunityEntry>,ResourceCommunityEntries)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1056044"></a>

## SHomeScreen::Construct

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 48 · prototype

```
void SHomeScreen::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055996)

Комментарий исходника

```
Constructs the HomeScreen widget
```

<a id="sym-1056045"></a>

## SHomeScreen::OnTabForegrounded

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 51 · prototype

```
void SHomeScreen::OnTabForegrounded(TSharedPtr<SDockTab> NewForegroundTab,TSharedPtr<SDockTab> BackgroundTab)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056001)

Комментарий исходника

```
Used when the HomeScreen tab becomes visible to start the internet connection check or to stop it when it goes in the background
```

<a id="sym-1056046"></a>

## SHomeScreen::Tick

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 54 · prototype

```
void SHomeScreen::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1056.md#sym-1056000)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1056047"></a>

## SHomeScreen::OnCreateProjectDialog

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 59 · prototype

```
FReply SHomeScreen::OnCreateProjectDialog(bool bInAllowProjectOpening,bool bInAllowProjectCreation)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056002)

Комментарий исходника

```
Opens the Create Project dialog
```

<a id="sym-1056048"></a>

## SHomeScreen::OnLinkClicked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 62 · prototype

```
FReply SHomeScreen::OnLinkClicked(TAttribute<FString> InURL,const EHomeScreenElement InElement) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056003)

Комментарий исходника

```
Handle the clicked links event
```

<a id="sym-1056049"></a>

## SHomeScreen::OnLinkClicked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 65 · prototype

```
FReply SHomeScreen::OnLinkClicked(FString InURL,const EHomeScreenElement InElement) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056004)

Комментарий исходника

```
Handle the clicked links event
```

<a id="sym-1056050"></a>

## SHomeScreen::OnWebLinkClicked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 68 · prototype

```
void SHomeScreen::OnWebLinkClicked(FString InURL) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056005)

Комментарий исходника

```
Handle a web link being clicked
```

<a id="sym-1056051"></a>

## SHomeScreen::IsMainHomeSectionChecked

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 71 · prototype

```
ECheckBoxState SHomeScreen::IsMainHomeSectionChecked(EMainSectionMenu InMainHomeSelection) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056006)

Комментарий исходника

```
Checks if a main home section is selected
```

<a id="sym-1056052"></a>

## SHomeScreen::OnMainHomeSectionChanged

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 74 · prototype

```
void SHomeScreen::OnMainHomeSectionChanged(ECheckBoxState InCheckBoxState,EMainSectionMenu InMainHomeSelection,bool bSkipAnalytics=false)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056007)

Комментарий исходника

```
Handles changes to the main home section
```

<a id="sym-1056053"></a>

## SHomeScreen::OnLoadAtStartupSettingChanged

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 77 · prototype

```
void SHomeScreen::OnLoadAtStartupSettingChanged(EAutoLoadProject InAutoLoadOption)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056008)

Комментарий исходника

```
Callback from the HomeScreenSettings when the LoadAtStartup property change
```

<a id="sym-1056054"></a>

## SHomeScreen::OnAutoLoadOptionChanged

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 80 · prototype

```
FReply SHomeScreen::OnAutoLoadOptionChanged(EAutoLoadProject InAutoLoadOption)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056009)

Комментарий исходника

```
Handles changes to autoload last project selection
```

<a id="sym-1056055"></a>

## SHomeScreen::IsAutoLoadOptionCheckVisible

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 83 · prototype

```
EVisibility SHomeScreen::IsAutoLoadOptionCheckVisible(EAutoLoadProject InAutoLoadOption) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056010)

Комментарий исходника

```
True if the current AutoLoad option match the given InAutoLoadOption
```

<a id="sym-1056056"></a>

## SHomeScreen::IsCheckBoxCheckedOrHovered

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 86 · prototype

```
bool SHomeScreen::IsCheckBoxCheckedOrHovered(const TSharedPtr<SCheckBox> InCheckBox) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056011)

Комментарий исходника

```
Checks if a checkbox is checked or hovered
```

<a id="sym-1056057"></a>

## SHomeScreen::GetMainSectionCheckBoxColor

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 89 · prototype

```
FSlateColor SHomeScreen::GetMainSectionCheckBoxColor(const TSharedPtr<SCheckBox> InCheckBox) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056012)

Комментарий исходника

```
Gets the color of the main section checkbox icon and text
```

<a id="sym-1056058"></a>

## SHomeScreen::GetResourceAndSocialMediaButtonColor

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 92 · prototype

```
FSlateColor SHomeScreen::GetResourceAndSocialMediaButtonColor(const TSharedPtr<SButton> InButton) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056013)

Комментарий исходника

```
Gets the color of resource and social media section icon and text
```

<a id="sym-1056059"></a>

## SHomeScreen::CreateMainSectionCheckBox

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 95 · prototype

```
void SHomeScreen::CreateMainSectionCheckBox(TSharedPtr<SCheckBox> & OutCheckBox,EMainSectionMenu InMainHomeSelection,const FText & InText,const FSlateBrush * InImage)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056014)

Комментарий исходника

```
Creates a main section checkboxes
```

<a id="sym-1056060"></a>

## SHomeScreen::CreateResourceButtons

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 98 · prototype

```
void SHomeScreen::CreateResourceButtons(TSharedPtr<SButton> & OutButton,TAttribute<FString> InLink,const FText & InText,const FSlateBrush * InImage)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056016)

Комментарий исходника

```
Creates resource buttons
```

<a id="sym-1056061"></a>

## SHomeScreen::CreateSocialMediaButtons

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 101 · prototype

```
void SHomeScreen::CreateSocialMediaButtons(TSharedPtr<SButton> & OutButton,FString InLink,const FSlateBrush * InImage)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056017)

Комментарий исходника

```
Creates social media buttons
```

<a id="sym-1056062"></a>

## SHomeScreen::CreateWebBrowserWidgetIfNeeded

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 104 · prototype

```
void SHomeScreen::CreateWebBrowserWidgetIfNeeded()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056018)

Комментарий исходника

```
Creates the webbrowser widget if not initialized yet
```

<a id="sym-1056063"></a>

## SHomeScreen::CreateComboButtonMenuContentWidget

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 107 · prototype

```
TSharedRef<SWidget> SHomeScreen::CreateComboButtonMenuContentWidget()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056023)

Комментарий исходника

```
Creates the content widget for the combo button menu
```

<a id="sym-1056064"></a>

## SHomeScreen::CheckInternetConnection

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 110 · prototype

```
void SHomeScreen::CheckInternetConnection()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056024)

Комментарий исходника

```
Checks the internet connection
```

<a id="sym-1056065"></a>

## SHomeScreen::IsConnectedToInternet

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 113 · prototype

```
bool SHomeScreen::IsConnectedToInternet() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056026)

Комментарий исходника

```
Returns whether the system is connected to the internet
```

<a id="sym-1056066"></a>

## SHomeScreen::IsMainSectionEnabled

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 116 · prototype

```
bool SHomeScreen::IsMainSectionEnabled(EMainSectionMenu InHomeSection) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056027)

Комментарий исходника

```
Returns whether the main section is enabled
```

<a id="sym-1056067"></a>

## SHomeScreen::GetNoInternetIconIndex

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 119 · prototype

```
int32 SHomeScreen::GetNoInternetIconIndex() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056028)

Комментарий исходника

```
Gets the index of the SWidgetSwitcher for the no internet icon, either NoInternet or Loading when retrying
```

<a id="sym-1056068"></a>

## SHomeScreen::OnNavigateToSection

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 122 · prototype

```
void SHomeScreen::OnNavigateToSection(EMainSectionMenu InSectionToNavigate)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056029)

Комментарий исходника

```
Handles navigation to a section from a web request
```

<a id="sym-1056069"></a>

## SHomeScreen::OnOpenGettingStartedProject

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 125 · prototype

```
void SHomeScreen::OnOpenGettingStartedProject()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056030)

Комментарий исходника

```
Handles the getting started template project creation
```

<a id="sym-1056070"></a>

## SHomeScreen::GetAutoLoadProjectComboBoxLabelText

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 128 · prototype

```
FText SHomeScreen::GetAutoLoadProjectComboBoxLabelText() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056031)

Комментарий исходника

```
Gets the label text for the autoload project combo box
```

<a id="sym-1056071"></a>

## SHomeScreen::OnInternetConnectionRetried

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 131 · prototype

```
FReply SHomeScreen::OnInternetConnectionRetried()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056032)

Комментарий исходника

```
Executed when clicking on the Reconnect button when no internet connection is detected
```

<a id="sym-1056072"></a>

## SHomeScreen::HasAlreadyLatestEngineProject

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 134 · prototype

```
bool SHomeScreen::HasAlreadyLatestEngineProject() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056033)

Комментарий исходника

```
Whether the current user already created project with this Engine version
```

<a id="sym-1056073"></a>

## SHomeScreen::StartInternetConnectionTickCheck

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 137 · prototype

```
void SHomeScreen::StartInternetConnectionTickCheck()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056034)

Комментарий исходника

```
Create and bind a function to check for internet connection from the TimerManager
```

<a id="sym-1056074"></a>

## SHomeScreen::StopInternetConnectionTickCheck

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 140 · prototype

```
void SHomeScreen::StopInternetConnectionTickCheck()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056036)

Комментарий исходника

```
Unbind the function to check for internet connection from the TimerManager
```

<a id="sym-1056075"></a>

## SHomeScreen::RegisterOnDestructedAnalyticEvent

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.h, строка 143 · prototype

```
void SHomeScreen::RegisterOnDestructedAnalyticEvent()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056037)

Комментарий исходника

```
Register an analytic event when the HomeScreen is destroyed
```

<a id="sym-1056076"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/MainFrame/Private/MainFrameLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMainFrame,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1056077"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(LogMainFrame)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1056078"></a>

## StaticGetApplicationTitle

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 68 · function

```
const FText StaticGetApplicationTitle(const bool bIncludeGameName)
```

AST · строки 68–91

```
70 Объявляет — static const FText ApplicationTitle = NSLOCTEXT("UnrealEditor", "ApplicationTitle", "Unreal Editor");
72 Если (bIncludeGameName && FApp::HasProjectName())
74   Объявляет — FFormatNamedArguments Args;
75   Вызывает Args.Add(TEXT("GameName"), FText::FromString( FString( FApp::GetProjectName())))
76   Вызывает Args.Add(TEXT("AppTitle"), ApplicationTitle)
78   Объявляет — const EBuildConfiguration BuildConfig = FApp::GetBuildConfiguration();
80   Если (BuildConfig != EBuildConfiguration::Shipping && BuildConfig != EBuildConfiguration::Development && BuildConfig != EBuildConfiguration::Unknown)
82     Вызывает Args.Add( TEXT("Config"), EBuildConfigurations::ToText(BuildConfig))
84     Возвращает FText::Format( NSLOCTEXT("UnrealEditor", "AppTitleGameNameWithConfig", "{GameName} [{Config}] - {AppTitle}"), Args )
87   Возвращает FText::Format( NSLOCTEXT("UnrealEditor", "AppTitleGameName", "{GameName} - {AppTitle}"), Args )
90 Возвращает ApplicationTitle
```

<a id="sym-1056079"></a>

## HomeScreenHelper::GetUEResourceEntries

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 96 · function

```
TArray<FHomeScreenResourceCommunityEntry> HomeScreenHelper::GetUEResourceEntries()
```

AST · строки 96–174

```
98 Объявляет — TArray<FHomeScreenResourceCommunityEntry> DefaultEntries;
100 Объявляет — FString EngineVersionString = FEngineVersion::Current().ToString(EVersionComponent::Minor);
101 Записывает в EngineVersionString значение EngineVersionString.Replace(TEXT("."), TEXT("-"))
104 Объявляет — FHomeScreenResourceCommunityEntry ForumEntry;
105 Записывает в ForumEntry.DisplayName значение LOCTEXT("ProjectHomeForumsButton", "Forums")
106 Записывает в ForumEntry.Link значение TAttribute<FString>::CreateLambda([]() { const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName(); const FString ForumLink = TEXT("https://forums.unrealengine.com/categories?tag=unreal-engine&locale=") + FullLocale; return ForumLink; })
114 Записывает в ForumEntry.IconBrushName значение TEXT("HomeScreen.Forum")
115 Вызывает DefaultEntries.Add(ForumEntry)
118 Объявляет — FHomeScreenResourceCommunityEntry DocumentationEntry;
119 Записывает в DocumentationEntry.DisplayName значение LOCTEXT("ProjectHomeDocumentation", "Documentation")
120 Записывает в DocumentationEntry.Link значение TAttribute<FString>::CreateLambda([EngineVersionString]() { const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName(); const FString DocumentationLink = TEXT("https://dev.epicgames.com/documentation/") + FullLocale + TEXT("/unreal-engine/unreal-engine-") + EngineVersionString + TEXT("-documentation"); return DocumentationLink; })
131 Записывает в DocumentationEntry.IconBrushName значение TEXT("HomeScreen.Documentation")
132 Вызывает DefaultEntries.Add(DocumentationEntry)
135 Объявляет — FHomeScreenResourceCommunityEntry TutorialEntry;
136 Записывает в TutorialEntry.DisplayName значение LOCTEXT("ProjectHomeTutorialsButton", "Tutorials")
137 Записывает в TutorialEntry.Link значение TAttribute<FString>::CreateLambda([]() { const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName(); const FString TutorialLink = TEXT("https://dev.epicgames.com/community/unreal-engine/learning?locale=") + FullLocale; return TutorialLink; })
145 Записывает в TutorialEntry.IconBrushName значение TEXT("HomeScreen.Tutorial")
146 Вызывает DefaultEntries.Add(TutorialEntry)
149 Объявляет — FHomeScreenResourceCommunityEntry RoadmapEntry;
150 Записывает в RoadmapEntry.DisplayName значение LOCTEXT("ProjectHomeRoadmapButton", "Roadmap")
152 Записывает в RoadmapEntry.Link значение TEXT("https://unrealengine.com/roadmap")
153 Записывает в RoadmapEntry.IconBrushName значение TEXT("HomeScreen.Roadmap")
154 Вызывает DefaultEntries.Add(RoadmapEntry)
157 Объявляет — FHomeScreenResourceCommunityEntry ReleaseEntry;
158 Записывает в ReleaseEntry.DisplayName значение LOCTEXT("ProjectHomeReleaseNotesButton", "Release Notes")
159 Записывает в ReleaseEntry.Link значение TAttribute<FString>::CreateLambda([EngineVersionString]() { const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName(); const FString ReleaseLink = TEXT("https://dev.epicgames.com/documentation/") + FullLocale + TEXT("/unreal-engine/unreal-engine-") + EngineVersionString + TEXT("-release-notes"); return ReleaseLink; })
170 Записывает в ReleaseEntry.IconBrushName значение TEXT("HomeScreen.ReleaseNotes")
171 Вызывает DefaultEntries.Add(ReleaseEntry)
173 Возвращает DefaultEntries
```

<a id="sym-1056080"></a>

## HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0102

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 107 · function

```
HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0102()
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — []
108 Объявляет — const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName();
109 Объявляет — const FString ForumLink = TEXT("https://forums.unrealengine.com/categories?tag=unreal-engine&locale=") + FullLocale;
112 Возвращает ForumLink
```

<a id="sym-1056081"></a>

## HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0202

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 121 · function

```
HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0202()
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [EngineVersionString]
122 Объявляет — const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName();
123 Объявляет — const FString DocumentationLink = TEXT("https://dev.epicgames.com/documentation/") + FullLocale + TEXT("/unreal-engine/unreal-engine-") + EngineVersionString + TEXT("-documentation");
129 Возвращает DocumentationLink
```

<a id="sym-1056082"></a>

## HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0302

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 138 · function

```
HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0302()
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — []
139 Объявляет — const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName();
140 Объявляет — const FString TutorialLink = TEXT("https://dev.epicgames.com/community/unreal-engine/learning?locale=") + FullLocale;
143 Возвращает TutorialLink
```

<a id="sym-1056083"></a>

## HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0402

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 160 · function

```
HomeScreenHelper::GetUEResourceEntries::__anond56b9dab0402()
```

Лямбда AST · строки 160–169

```
159 Захват лямбды — [EngineVersionString]
161 Объявляет — const FString FullLocale = FInternationalization::Get().GetCurrentLanguage()->GetName();
162 Объявляет — const FString ReleaseLink = TEXT("https://dev.epicgames.com/documentation/") + FullLocale + TEXT("/unreal-engine/unreal-engine-") + EngineVersionString + TEXT("-release-notes");
168 Возвращает ReleaseLink
```

<a id="sym-1056084"></a>

## HomeScreenHelper::GetUESectionLinks

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 177 · function

```
FHomeScreenSectionToLinkMap HomeScreenHelper::GetUESectionLinks()
```

AST · строки 177–191

```
179 Объявляет — FHomeScreenSectionToLinkMap OutSectionLinks;
180 Объявляет — const FString EmptyURL = TEXT("");
181 Объявляет — const FString BaseURL = TEXT("https://editor.unrealengine.com");
182 Вызывает OutSectionLinks.Add(EMainSectionMenu::News, { BaseURL, TEXT("news"), EmptyURL})
184 Вызывает OutSectionLinks.Add(EMainSectionMenu::GettingStarted, { BaseURL, TEXT("get-started-with-unreal-engine"), EmptyURL})
186 Вызывает OutSectionLinks.Add(EMainSectionMenu::SampleProjects, { BaseURL, TEXT("samples"), EmptyURL})
188 Вызывает OutSectionLinks.Add(EMainSectionMenu::Home, { BaseURL, TEXT("recent-projects"), TEXT("no-projects")})
190 Возвращает OutSectionLinks
```

<a id="sym-1056085"></a>

## HomeScreenHelper::GetRecentProjectListWidget

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 193 · function

```
TSharedRef<SWidget> HomeScreenHelper::GetRecentProjectListWidget()
```

AST · строки 193–206

```
195 Возвращает SNew(SBox) .Padding(8.f) [ SNew(SBox) .HeightOverride(172.f) [ // Embedded should not show the HeaderBar and should not allow scrolling FGameProjectGenerationModule::Get() .CreateEmbeddedProjectBrowser() ] ]
```

<a id="sym-1056086"></a>

## HomeScreenHelper::GetHomeScreenSettings

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 209 · function

```
FHomeScreenWidgetSettings HomeScreenHelper::GetHomeScreenSettings()
```

AST · строки 209–219

```
211 Объявляет — FHomeScreenWidgetSettings HomeScreenWidgetSettings;
212 Записывает в HomeScreenWidgetSettings.ResourcesEntries значение GetUEResourceEntries()
213 Записывает в HomeScreenWidgetSettings.SectionLinks значение GetUESectionLinks()
214 Записывает в HomeScreenWidgetSettings.bAlwaysShowRecentList значение false
215 Записывает в HomeScreenWidgetSettings.RecentProjectListWidget значение GetRecentProjectListWidget()
216 Записывает в HomeScreenWidgetSettings.UnrealLogoBrush значение FAppStyle::GetBrush("HomeScreen.UnrealLogo")
217 Вызывает HomeScreenWidgetSettings.OnGetStartupSetting.BindUObject(GetMutableDefault<UHomeScreenSettings>(), &UHomeScreenSettings::GetLoadAtStartupSetting)
218 Возвращает HomeScreenWidgetSettings
```

<a id="sym-1056087"></a>

## FEditorHomeScreenProvider::Register

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 225 · function

```
void FEditorHomeScreenProvider::Register()
```

AST · строки 225–228

```
227 Вызывает IModularFeatures::Get().RegisterModularFeature(IHomeScreenProvider::GetModularFeatureName(), this)
```

<a id="sym-1056088"></a>

## FEditorHomeScreenProvider::UnRegister

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 230 · function

```
void FEditorHomeScreenProvider::UnRegister()
```

AST · строки 230–233

```
232 Вызывает IModularFeatures::Get().UnregisterModularFeature(IHomeScreenProvider::GetModularFeatureName(), this)
```

<a id="sym-1056089"></a>

## FEditorHomeScreenProvider::IsRequestingHomeScreenPageControl

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 235 · function

```
bool FEditorHomeScreenProvider::IsRequestingHomeScreenPageControl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 235–238

```
237 Возвращает true
```

<a id="sym-1056090"></a>

## FEditorHomeScreenProvider::GetHomeScreenPriority

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 240 · function

```
int32 FEditorHomeScreenProvider::GetHomeScreenPriority()
```

AST · строки 240–244

```
243 Возвращает -1
```

<a id="sym-1056091"></a>

## FEditorHomeScreenProvider::GetHomeScreenWidgetSettings

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 246 · function

```
FHomeScreenWidgetSettings FEditorHomeScreenProvider::GetHomeScreenWidgetSettings() const
```

Возвращает результат HomeScreenHelper::GetHomeScreenSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–250

```
249 Возвращает HomeScreenHelper::GetHomeScreenSettings()
```

<a id="sym-1056092"></a>

## FProjectDialogProvider::Register

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 255 · function

```
void FProjectDialogProvider::Register()
```

AST · строки 255–258

```
257 Вызывает IModularFeatures::Get().RegisterModularFeature(IEditorMainFrameProvider::GetModularFeatureName(), this)
```

<a id="sym-1056093"></a>

## FProjectDialogProvider::UnRegister

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 260 · function

```
void FProjectDialogProvider::UnRegister()
```

AST · строки 260–263

```
262 Вызывает IModularFeatures::Get().UnregisterModularFeature(IEditorMainFrameProvider::GetModularFeatureName(), this)
```

<a id="sym-1056094"></a>

## FProjectDialogProvider::IsRequestingMainFrameControl

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 265 · function

```
bool FProjectDialogProvider::IsRequestingMainFrameControl() const
```

AST · строки 265–268

```
267 Возвращает !FApp::HasProjectName()
```

<a id="sym-1056095"></a>

## FProjectDialogProvider::GetDesiredWindowConfiguration

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 270 · function

```
FMainFrameWindowOverrides FProjectDialogProvider::GetDesiredWindowConfiguration() const
```

AST · строки 270–299

```
272 Объявляет — bool bIsHomeScreenEnabled = UE::Editor::HomeScreen::IsHomeScreenEnabled();
274 Объявляет — FMainFrameWindowOverrides ProjectDialogWindowConfig;
279 Записывает в ProjectDialogWindowConfig.bEmbedTitleAreaContent значение false
282 Записывает в ProjectDialogWindowConfig.bInitiallyMaximized значение bIsHomeScreenEnabled
284 Записывает в ProjectDialogWindowConfig.WindowSize значение bIsHomeScreenEnabled ? TOptional<FVector2D>() : FMainFrameModule::GetProjectBrowserWindowSize()
286 Записывает в ProjectDialogWindowConfig.bIsUserSizable значение true
287 Записывает в ProjectDialogWindowConfig.bSupportsMaximize значение true
288 Записывает в ProjectDialogWindowConfig.bSupportsMinimize значение true
289 Записывает в ProjectDialogWindowConfig.CenterRules значение EAutoCenter::PreferredWorkArea
291 Записывает в ProjectDialogWindowConfig.WindowTitle значение LOCTEXT("ProjectBrowserDialogTitle", "Unreal Project Browser")
292 Если (bIsHomeScreenEnabled)
294   Объявляет — const FString EngineVersionString = FEngineVersion::Current().ToString(EVersionComponent::Minor);
295   Записывает в ProjectDialogWindowConfig.WindowTitle значение FText::Format(LOCTEXT("HomeScreenDialogTitle", "Unreal Engine {0}"), FText::FromString(EngineVersionString))
295   Операция — ;
298 Возвращает ProjectDialogWindowConfig
```

<a id="sym-1056096"></a>

## FProjectDialogProvider::CreateMainFrameContentWidget

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 301 · function

```
TSharedRef<SWidget> FProjectDialogProvider::CreateMainFrameContentWidget() const
```

AST · строки 301–309

```
303 Если (UE::Editor::HomeScreen::IsHomeScreenEnabled())
305   Возвращает IMainFrameModule::Get().CreateHomeScreenWidget({}, HomeScreenHelper::GetHomeScreenSettings())
308 Возвращает FGameProjectGenerationModule::Get().CreateGameProjectDialog(/*bAllowProjectOpening=*/true, /*bAllowProjectCreate=*/true)
```

<a id="sym-1056097"></a>

## FMainFrameModule::CreateDefaultMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 314 · function

```
void FMainFrameModule::CreateDefaultMainFrame(const bool bStartImmersive,const bool bStartPIE)
```

Передаёт управление CreateDefaultMainFrameAuxiliary с аргументами bStartImmersive, bStartPIE, /*bIsBeingRecreated*/false. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает CreateDefaultMainFrameAuxiliary(bStartImmersive, bStartPIE, /*bIsBeingRecreated*/false)
```

<a id="sym-1056098"></a>

## FMainFrameModule::RecreateDefaultMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 319 · function

```
void FMainFrameModule::RecreateDefaultMainFrame(const bool bStartImmersive,const bool bStartPIE)
```

AST · строки 319–335

```
321 Вызывает check(!bRecreatingDefaultMainFrame)
322 Объявляет — TGuardValue<bool> GuardRecreatingDefaultMainFrame(bRecreatingDefaultMainFrame, true);
325 Если (IsWindowInitialized())
328   Вызывает FGlobalTabmanager::Get()->CloseAllAreas()
331   Вызывает FSlateApplication::Get().CloseAllWindowsImmediately()
334 Вызывает CreateDefaultMainFrameAuxiliary(bStartImmersive, bStartPIE, /*bIsBeingRecreated*/true)
```

<a id="sym-1056099"></a>

## FMainFrameModule::ReconstructDefaultMainFrameContent

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 337 · function

```
void FMainFrameModule::ReconstructDefaultMainFrameContent(const bool bStartImmersive,const bool bStartPIE)
```

AST · строки 337–361

```
340 Вызывает check(!bRecreatingDefaultMainFrame)
341 Объявляет — TGuardValue<bool> GuardRecreatingDefaultMainFrame(bRecreatingDefaultMainFrame, true);
344 Если (IsWindowInitialized())
347   Вызывает FGlobalTabmanager::Get()->CloseAllAreas()
350   Объявляет — TArray<TSharedRef<SWindow>> TopLevelWindows = FSlateApplication::Get().GetTopLevelWindows();
351   Вызывает DestroyRegularAndNonRootWindows(TopLevelWindows)
354   Объявляет — TArray<TSharedRef<SWindow>> OutVisibleWindows;
355   Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(OutVisibleWindows)
356   Вызывает DestroyRegularAndNonRootWindows(OutVisibleWindows)
359   Вызывает CreateDefaultMainFrameAuxiliary(bStartImmersive, bStartPIE, false, true)
```

<a id="sym-1056100"></a>

## FMainFrameModule::CreateDefaultMainFrameAuxiliary

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 363 · function

```
void FMainFrameModule::CreateDefaultMainFrameAuxiliary(const bool bStartImmersive,const bool bStartPIE,const bool bIsBeingRecreated,const bool bIsJustCreatingContent)
```

AST с фрагментами · строки 363–729

```
365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMainFrameModule::CreateDefaultMainFrame)
367 Если (!IsWindowInitialized() || bIsJustCreatingContent)
369   Объявляет — FRootWindowLocation DefaultWindowLocation;
371   Объявляет — FMainFrameWindowOverrides WindowConfig;
372   Объявляет — bool bShowStartupDialogInPlaceOfMainEditor = false;
373   Объявляет — TSharedPtr<SWidget> MainFrameContent;
375   Вызывает FGameProjectGenerationModule::Get()
377   Объявляет — TArray<IEditorMainFrameProvider*> MainFrameProviders = IModularFeatures::Get().GetModularFeatureImplementations<IEditorMainFrameProvider>(IEditorMainFrameProvider::GetModularFeatureName());
378   Перебор — for (IEditorMainFrameProvider* Provider: MainFrameProviders)
380     Если (Provider && Provider->IsRequestingMainFrameControl())
382       Записывает в WindowConfig значение Provider->GetDesiredWindowConfiguration()
383       Записывает в MainFrameContent значение Provider->CreateMainFrameContentWidget()
384       Записывает в bShowStartupDialogInPlaceOfMainEditor значение true
387       Выходит из ближайшего цикла или switch — break;
391   Если (WindowConfig.ScreenPosition.IsSet())
393     Записывает в DefaultWindowLocation.ScreenPosition значение WindowConfig.ScreenPosition.GetValue()
395   Если (WindowConfig.WindowSize.IsSet())
397     Записывает в DefaultWindowLocation.WindowSize значение WindowConfig.WindowSize.GetValue()
399   Если (WindowConfig.bInitiallyMaximized.IsSet())
401     Записывает в DefaultWindowLocation.InitiallyMaximized значение WindowConfig.bInitiallyMaximized.GetValue()
404   Если (!bShowStartupDialogInPlaceOfMainEditor)
406     Если ( bStartImmersive )
409       Записывает в DefaultWindowLocation.InitiallyMaximized значение true
412     Объявляет — const bool bIncludeGameName = true;
413     Записывает в WindowConfig.WindowTitle значение GetApplicationTitle( bIncludeGameName )
416   Объявляет — const FText CloseButtonToolTipText = LOCTEXT("MainFrameModuleCloseButtonToolTip", "Close Unreal Editor");
419   Объявляет — TSharedPtr<SWindow> RootWindowPtr = GetParentWindow();
420   Если (!RootWindowPtr.IsValid())
422     Объявляет — constexpr float MinWidthToAvoidOverlap = 900.f;
423     Объявляет — constexpr float MinHeightToAvoidOverlap = 640.f;
425     Объявляет — TSharedRef<SWindow> RootWindow = SNew(SWindow) .AutoCenter(WindowConfig.CenterRules) .Title(WindowConfig.WindowTitle) .CloseButtonToolTipText(CloseButtonToolTipText) .ScreenPosition(DefaultWindowLocation.ScreenPosition) .ClientSize(DefaultWindowLocation.WindowSize) .CreateTitleBar(!WindowConfig.bEmbedTitleAreaContent) .SizingRule(WindowConfig.bIsUserSizable ? ESizingRule::UserSized : ESizingRule::FixedSize) .SupportsMaximize(WindowConfig.bSupportsMaximize)
434     Ветка препроцессора — #if PLATFORM_MAC
436       Фрагмент с неоднозначным синтаксисом — .
436       Вызывает SupportsTransparency(EWindowTransparency::PerPixel) #endif .SupportsMinimize(WindowConfig.bSupportsMinimize) .MinWidth(MinWidthToAvoidOverlap) .MinHeight(MinHeightToAvoidOverlap)
443       Если (DefaultWindowLocation.InitiallyMaximized)
445         Вызывает RootWindow->Maximize()
448       Объявляет — const bool bShowRootWindowImmediately = false;
449       Вызывает FSlateApplication::Get().AddWindow( RootWindow, bShowRootWindowImmediately )
451       Вызывает FGlobalTabmanager::Get()->SetRootWindow(RootWindow)
452       Вызывает FGlobalTabmanager::Get()->SetAllowWindowMenuBar(true)
454       Вызывает FSlateNotificationManager::Get().SetRootWindow(RootWindow)
456       Записывает в RootWindowPtr значение RootWindow
460   Вызывает check(RootWindowPtr.IsValid())
462   Объявляет — TSharedRef<SWindow> RootWindow = RootWindowPtr.ToSharedRef();
464   Если (bIsJustCreatingContent)
466     Если (DefaultWindowLocation.InitiallyMaximized)
470       Записывает в DefaultWindowLocation.WindowSize значение RootWindow->GetFullScreenInfo().GetSize()
472     Иначе
472       Если (DefaultWindowLocation.WindowSize.IsNearlyZero())
475         Объявляет — UE::Slate::FDeprecateVector2DResult SizeToRestore = RootWindow->GetSizeInScreen();
476         Записывает в DefaultWindowLocation.WindowSize значение SizeToRestore
479     Объявляет — SWindow::FArguments Args;
480     Вызывает Args.AutoCenter(WindowConfig.CenterRules) .Title(WindowConfig.WindowTitle) .CloseButtonToolTipText(CloseButtonToolTipText) .IsInitiallyMaximized(DefaultWindowLocation.InitiallyMaximized) .ScreenPosition( DefaultWindowLocation.ScreenPosition) .ClientSize(DefaultWindowLocation.WindowSize) .CreateTitleBar(!WindowConfig.bEmbedTitleAreaContent) .SizingRule(WindowConfig.bIsUserSizable ? ESizingRule::UserSized : ESizingRule::FixedSize) .SupportsMaximize(WindowConfig.bSupportsMaximize) .SupportsMinimize(WindowConfig.bSupportsMinimize)
491     Вызывает RootWindow->Construct(Args)
493     Если (DefaultWindowLocation.InitiallyMaximized)
495       Вызывает RootWindow->Maximize()
499   Объявляет — bool bLevelEditorIsMainTab = false;
500   Если (!bShowStartupDialogInPlaceOfMainEditor)
503     Объявляет — FDisplayMetrics DisplayMetrics;
504     Вызывает FSlateApplication::Get().GetDisplayMetrics( DisplayMetrics )
506     Объявляет — const float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint((float)DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, (float)DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
509     Объявляет — const float CenterScale = 0.65f;
510     Объявляет — const FVector2D DisplaySize( DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top );
513     Объявляет — const FVector2D WindowSize = (CenterScale * DisplaySize) / DPIScale;
532     Объявляет — const FName LayoutName = TEXT("UnrealEd_Layout_v1.6");
533     Объявляет — const TSharedRef<FTabManager::FLayout> DefaultLayout = // We persist the positioning of the level editor and the content browser. // The asset editors currently do not get saved. FTabManager::NewLayout(LayoutName) ->AddArea ( // level editor window FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(2.0f) ->AddTab("LevelEditor", ETabState::OpenedTab) ->AddTab("DockedToolkit", ETabState::ClosedTab) ) ) ->AddArea ( // toolkits window FTabManager::NewArea(WindowSize) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab("StandaloneToolkit", ETabState::ClosedTab) ) ) ->AddArea ( // settings window FTabManager::NewArea(WindowSize) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab("EditorSettings", ETabState::ClosedTab) ->AddTab("ProjectSettings", ETabState::ClosedTab) ->AddTab("PluginsEditor", ETabState::ClosedTab) ) );
574     Объявляет — const bool bPrimaryAreaMustHaveOpenedTabsToBeValid = true;
575     Объявляет — const EOutputCanBeNullptr OutputCanBeNullptr = EOutputCanBeNullptr::IfNoOpenTabValid;
576     Объявляет — TArray<FString> RemovedOlderLayoutVersions;
578     Объявляет — const TSharedRef<FTabManager::FLayout> LoadedLayout = bIsReCreatingDefaultLayoutAsFallback ? DefaultLayout : FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, DefaultLayout, OutputCanBeNullptr, RemovedOlderLayoutVersions);
584     Если (RemovedOlderLayoutVersions.Num() > 0)
587       Объявляет — const FText WarningText = FText::Format(LOCTEXT("MainFrameModuleVersionErrorBody", "The expected Unreal Editor layout version is \"{0}\", while only version \"{1}\" was found. I.e., the current layout was created with a previous version of Unreal that is deprecated and no longer compatible.\n\nUnreal will continue with the default layout for its current version, the deprecated one has been removed.\n\nYou can create and save your custom layouts with \"Window\"->\"Save Layout\"->\"Save Layout As...\"."), FText::FromString(LayoutName.ToString()), FText::FromString(RemovedOlderLayoutVersions[0]));
589       Вызывает UE_LOGF(LogMainFrame, Warning, "%ls", *WarningText.ToString())
591       Если (bIsBeingRecreated)
593         Вызывает FMessageDialog::Open(EAppMsgType::Ok, WarningText, LOCTEXT("MainFrameModuleVersionErrorTitle", "Unreal Editor Layout Version Mismatch"))
598     Объявляет — FToolMenuContext EmptyContext;
599     Вызывает MakeMainMenu(FGlobalTabmanager::Get(), "MainFrame.NomadMainMenu", EmptyContext)
601     Записывает в MainFrameContent значение FGlobalTabmanager::Get()->RestoreFrom(LoadedLayout, RootWindow, WindowConfig.bEmbedTitleAreaContent, OutputCanBeNullptr)
611     Объявляет — static bool bDidPathIssueInPreviousVersion = false;
612     Если (!bDidPathIssueInPreviousVersion)
614       Записывает в bDidPathIssueInPreviousVersion значение true
615       Вызывает RemovedOlderLayoutVersions.Reset()
617       Объявляет — const FName ProblematicLayoutName = TEXT("UnrealEd_Layout_v1.5");
618       Объявляет — const TSharedRef<FTabManager::FLayout> Layout = // We persist the positioning of the level editor and the content browser. // The asset editors currently do not get saved. FTabManager::NewLayout(ProblematicLayoutName) ->AddArea ( // level editor window FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(2.0f) ->AddTab("LevelEditor", ETabState::OpenedTab) ->AddTab("DockedToolkit", ETabState::ClosedTab) ) ) ->AddArea ( // toolkits window FTabManager::NewArea(WindowSize) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab("StandaloneToolkit", ETabState::ClosedTab) ) ) ->AddArea ( // settings window FTabManager::NewArea(WindowSize) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->AddTab("EditorSettings", ETabState::ClosedTab) ->AddTab("ProjectSettings", ETabState::ClosedTab) ->AddTab("PluginsEditor", ETabState::ClosedTab) ) );
661       Объявляет — const TSharedRef<FTabManager::FLayout> LayoutToFix = FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout, OutputCanBeNullptr, RemovedOlderLayoutVersions);
663       Объявляет — const TSharedPtr<FTabManager::FArea> PrimaryArea = LayoutToFix->GetPrimaryArea().Pin();
664       Если (PrimaryArea && PrimaryArea->WindowPlacement != FTabManager::FArea::EWindowPlacementInternal::Placement_NoWindow)
666         Записывает в PrimaryArea->WindowPlacement значение FTabManager::FArea::EWindowPlacementInternal::Placement_NoWindow
667         Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToFix)
672     Если (!MainFrameContent.IsValid())
675       Вызывает check(!bIsReCreatingDefaultLayoutAsFallback)
676       Объявляет — TGuardValue<bool> GuardRecreatingDefaultLayoutFallback(bIsReCreatingDefaultLayoutAsFallback, true);
678       Объявляет — TGuardValue<bool> GuardRecreatingDefaultMainFrame(bRecreatingDefaultMainFrame, true);
681       Вызывает FGlobalTabmanager::Get()->CloseAllAreas()
682       Вызывает FSlateApplication::Get().CloseAllWindowsImmediately()
685       Вызывает UE_LOGF(LogMainFrame, Warning, "UnrealEd layout could not be loaded from the config files, we will use the default provided by the code")
687       Вызывает CreateDefaultMainFrame(bStartImmersive, bStartPIE)
688       Завершает вызов без значения
690     Записывает в bLevelEditorIsMainTab значение true
693   Вызывает check(MainFrameContent.IsValid())
694   Вызывает RootWindow->SetContent(MainFrameContent.ToSharedRef())
696   Объявляет — TSharedPtr<SDockTab> MainTab;
697   Если ( bLevelEditorIsMainTab )
699     Записывает в MainTab значение FGlobalTabmanager::Get()->TryInvokeTab( FTabId("LevelEditor") )
702     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>(TEXT("MessageLog"));
703     Вызывает MessageLogModule.EnableMessageLogDisplay(!FApp::IsUnattended())
707   Вызывает MainFrameHandler->OnMainFrameGenerated( MainTab, RootWindow )
709   Если (bDelayedShowMainFrame)
712     Вызывает DelayedShowMainFrameDelegate.BindLambda([this, RootWindow, bStartImmersive, bStartPIE]() { // Show the window! MainFrameHandler->ShowMainFrameWindow(RootWindow, bStartImmersive, bStartPIE); })
718   Иначе
721     Вызывает MainFrameHandler->ShowMainFrameWindow(RootWindow, bStartImmersive, bStartPIE)
724   Записывает в MRUFavoritesList значение new FMainMRUFavoritesList
725   Вызывает MRUFavoritesList->ReadFromINI()
727   Вызывает MainFrameCreationFinishedEvent.Broadcast(RootWindow, bShowStartupDialogInPlaceOfMainEditor)
```

<a id="sym-1056101"></a>

## FMainFrameModule::CreateDefaultMainFrameAuxiliary::__anond56b9dab0502

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 713 · function

```
FMainFrameModule::CreateDefaultMainFrameAuxiliary::__anond56b9dab0502()
```

Лямбда AST · строки 713–716

```
712 Захват лямбды — [this, RootWindow, bStartImmersive, bStartPIE]
715 Вызывает MainFrameHandler->ShowMainFrameWindow(RootWindow, bStartImmersive, bStartPIE)
```

<a id="sym-1056102"></a>

## FMainFrameModule::IsRecreatingDefaultMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 731 · function

```
bool FMainFrameModule::IsRecreatingDefaultMainFrame() const
```

AST · строки 731–734

```
733 Возвращает bRecreatingDefaultMainFrame
```

<a id="sym-1056103"></a>

## FMainFrameModule::MakeMainMenu

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 737 · function

```
TSharedRef<SWidget> FMainFrameModule::MakeMainMenu(const TSharedPtr<FTabManager> & TabManager,const FName MenuName,FToolMenuContext & ToolMenuContext) const
```

AST · строки 737–743

```
740 Вызывает FGlobalEditorCommonCommands::Register()
742 Возвращает FMainMenu::MakeMainMenu(TabManager, MenuName, ToolMenuContext)
```

<a id="sym-1056104"></a>

## FMainFrameModule::MakeDeveloperTools

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 745 · function

```
TSharedRef<SWidget> FMainFrameModule::MakeDeveloperTools(const TArray<FMainFrameDeveloperTool> & AdditionalTools) const
```

AST · строки 745–918

```
747 Операция — struct Local { static FText GetFrameRateAsString() { // Clamp to avoid huge averages at startup or after hitches const float AverageFPS = 1.0f / FSlateApplication::Get().GetAverageDeltaTime(); const float ClampedFPS = ( AverageFPS < 0.0f || AverageFPS > 4000.0f ) ? 0.0f : AverageFPS; static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1); return FText::AsNumber( ClampedFPS, &FormatOptions ); } static FText GetFrameTimeAsString() { // Clamp to avoid huge averages at startup or after hitches const float AverageMS = FSlateApplication::Get().GetAverageDeltaTime() * 1000.0f; const float ClampedMS = ( AverageMS < 0.0f || AverageMS > 4000.0f ) ? 0.0f : AverageMS; static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1); static const FText FrameTimeFmt = FText::FromString(TEXT("{0} ms")); return FText::Format( FrameTimeFmt, FText::AsNumber( ClampedMS, &FormatOptions ) ); } static FText GetMemoryAsString() { // Only refresh process memory allocated after every so often, to reduce fixed frame time overhead static SIZE_T StaticLastTotalAllocated = 0; static int32 QueriesUntilUpdate = 1; if( --QueriesUntilUpdate <= 0 ) { // Query OS for process memory used FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats(); StaticLastTotalAllocated = MemoryStats.UsedPhysical; // Wait 60 queries until we refresh memory again QueriesUntilUpdate = 60; } static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2); static const FText MemorySizeFmt = FText::FromString(TEXT("{0} mb")); return FText::Format( MemorySizeFmt, FText::AsNumber( (float)StaticLastTotalAllocated / ( 1024.0f * 1024.0f ), &FormatOptions ) ); } static FText GetUObjectCountAsString() { return FText::AsNumber(GUObjectArray.GetObjectArrayNumMinusAvailable()); } #if STALL_DETECTOR static FText GetStallCountAsString() { return FText::AsNumber(UE::FStallDetectorStats::TotalTriggeredCount.Get()); } #endif // STALL_DETECTOR static void OpenVideo( FString SourceFilePath ) { FPlatformProcess::ExploreFolder( *( FPaths::GetPath(SourceFilePath) ) ); } /** @return Returns true if frame rate and memory should be displayed in the UI */ static EVisibility ShouldShowFrameRateAndMemory() { return GetDefault<UEditorPerformanceSettings>()->bShowFrameRateAndMemory ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; } static void AddSlot(TSharedRef<SHorizontalBox>& HorizontalBox, const FSlateFontInfo& LabelFont, const FSlateFontInfo& ValueFont, const FMainFrameDeveloperTool& DeveloperTool) { HorizontalBox->AddSlot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(DeveloperTool.Visibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(DeveloperTool.Label) .Font(LabelFont) .ColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(DeveloperTool.Value) .Font(ValueFont) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ] ]; } }
849 Объявляет — const FSlateFontInfo& SmallFixedFont = FAppStyle::GetFontStyle(TEXT("MainFrame.DebugTools.SmallFont") );
850 Объявляет — const FSlateFontInfo& NormalFixedFont = FAppStyle::GetFontStyle(TEXT("MainFrame.DebugTools.NormalFont") );
851 Объявляет — const FSlateFontInfo& LabelFont = FAppStyle::GetFontStyle(TEXT("MainFrame.DebugTools.LabelFont") );
853 Объявляет — TSharedRef<SHorizontalBox> DeveloperToolWidget = SNew( SHorizontalBox ) .Visibility(GIsDemoMode ? EVisibility::Collapsed : EVisibility::HitTestInvisible);
857 Перебор — for (const FMainFrameDeveloperTool& DeveloperTool : AdditionalTools)
859   Вызывает Local::AddSlot(DeveloperToolWidget, LabelFont, NormalFixedFont, DeveloperTool)
863 Объявляет — FMainFrameDeveloperTool FpsDeveloperTool;
864 Записывает в FpsDeveloperTool.Visibility значение TAttribute<EVisibility>::Create(&Local::ShouldShowFrameRateAndMemory)
865 Записывает в FpsDeveloperTool.Label значение LOCTEXT("FrameRateLabel", "FPS: ")
866 Записывает в FpsDeveloperTool.Value значение TAttribute<FText>::Create(&Local::GetFrameRateAsString)
867 Вызывает Local::AddSlot(DeveloperToolWidget, LabelFont, NormalFixedFont, FpsDeveloperTool)
870 Объявляет — FMainFrameDeveloperTool FrameDeveloperTool;
871 Записывает в FrameDeveloperTool.Visibility значение TAttribute<EVisibility>::Create(&Local::ShouldShowFrameRateAndMemory)
872 Записывает в FrameDeveloperTool.Label значение LOCTEXT("FrameRate/FrameTime", "/ ")
873 Записывает в FrameDeveloperTool.Value значение TAttribute<FText>::Create(&Local::GetFrameTimeAsString)
874 Вызывает Local::AddSlot(DeveloperToolWidget, LabelFont, NormalFixedFont, FrameDeveloperTool)
877 Объявляет — FMainFrameDeveloperTool MemDeveloperTool;
878 Записывает в MemDeveloperTool.Visibility значение TAttribute<EVisibility>::Create(&Local::ShouldShowFrameRateAndMemory)
879 Записывает в MemDeveloperTool.Label значение LOCTEXT("MemoryLabel", "Mem: ")
880 Записывает в MemDeveloperTool.Value значение TAttribute<FText>::Create(&Local::GetMemoryAsString)
881 Вызывает Local::AddSlot(DeveloperToolWidget, LabelFont, NormalFixedFont, MemDeveloperTool)
884 Объявляет — FMainFrameDeveloperTool ObjDeveloperTool;
885 Записывает в ObjDeveloperTool.Visibility значение TAttribute<EVisibility>::Create(&Local::ShouldShowFrameRateAndMemory)
886 Записывает в ObjDeveloperTool.Label значение LOCTEXT("UObjectCountLabel", "Objs: ")
887 Записывает в ObjDeveloperTool.Value значение TAttribute<FText>::Create(&Local::GetUObjectCountAsString)
888 Вызывает Local::AddSlot(DeveloperToolWidget, LabelFont, NormalFixedFont, ObjDeveloperTool)
891 Ветка препроцессора — #if STALL_DETECTOR
892   Объявляет — FMainFrameDeveloperTool StallsDeveloperTool;
893   Записывает в StallsDeveloperTool.Visibility значение TAttribute<EVisibility>::Create(&Local::ShouldShowFrameRateAndMemory)
894   Записывает в StallsDeveloperTool.Label значение LOCTEXT("StallsLabel", "Stalls: ")
895   Записывает в StallsDeveloperTool.Value значение TAttribute<FText>::Create(&Local::GetStallCountAsString)
896   Вызывает Local::AddSlot(DeveloperToolWidget, LabelFont, NormalFixedFont, StallsDeveloperTool)
902 Возвращает SNew( SBorder ) .Visibility( EVisibility::SelfHitTestInvisible ) .Padding( FMargin(0.0f, 0.0f, 0.0f, 1.0f) ) .VAlign(VAlign_Bottom) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ SNew( SHorizontalBox ) .Visibility( EVisibility::SelfHitTestInvisible ) + SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f ) [ DeveloperToolWidget ] ]
```

<a id="sym-1056105"></a>

## FMainFrameModule::MakeDeveloperTools::Local::GetFrameRateAsString

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 749 · function

```
FText FMainFrameModule::MakeDeveloperTools::Local::GetFrameRateAsString()
```

AST · строки 749–759

```
752 Объявляет — const float AverageFPS = 1.0f / FSlateApplication::Get().GetAverageDeltaTime();
753 Объявляет — const float ClampedFPS = ( AverageFPS < 0.0f || AverageFPS > 4000.0f ) ? 0.0f : AverageFPS;
755 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
758 Возвращает FText::AsNumber( ClampedFPS, &FormatOptions )
```

<a id="sym-1056106"></a>

## FMainFrameModule::MakeDeveloperTools::Local::GetFrameTimeAsString

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 761 · function

```
FText FMainFrameModule::MakeDeveloperTools::Local::GetFrameTimeAsString()
```

AST · строки 761–772

```
764 Объявляет — const float AverageMS = FSlateApplication::Get().GetAverageDeltaTime() * 1000.0f;
765 Объявляет — const float ClampedMS = ( AverageMS < 0.0f || AverageMS > 4000.0f ) ? 0.0f : AverageMS;
767 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
770 Объявляет — static const FText FrameTimeFmt = FText::FromString(TEXT("{0} ms"));
771 Возвращает FText::Format( FrameTimeFmt, FText::AsNumber( ClampedMS, &FormatOptions ) )
```

<a id="sym-1056107"></a>

## FMainFrameModule::MakeDeveloperTools::Local::GetMemoryAsString

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 774 · function

```
FText FMainFrameModule::MakeDeveloperTools::Local::GetMemoryAsString()
```

AST · строки 774–794

```
777 Объявляет — static SIZE_T StaticLastTotalAllocated = 0;
778 Объявляет — static int32 QueriesUntilUpdate = 1;
779 Если ( --QueriesUntilUpdate <= 0 )
782   Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
783   Записывает в StaticLastTotalAllocated значение MemoryStats.UsedPhysical
786   Записывает в QueriesUntilUpdate значение 60
789 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
792 Объявляет — static const FText MemorySizeFmt = FText::FromString(TEXT("{0} mb"));
793 Возвращает FText::Format( MemorySizeFmt, FText::AsNumber( (float)StaticLastTotalAllocated / ( 1024.0f * 1024.0f ), &FormatOptions ) )
```

<a id="sym-1056108"></a>

## FMainFrameModule::MakeDeveloperTools::Local::GetUObjectCountAsString

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 796 · function

```
FText FMainFrameModule::MakeDeveloperTools::Local::GetUObjectCountAsString()
```

AST · строки 796–799

```
798 Возвращает FText::AsNumber(GUObjectArray.GetObjectArrayNumMinusAvailable())
```

<a id="sym-1056109"></a>

## FMainFrameModule::MakeDeveloperTools::Local::GetStallCountAsString

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 802 · function

```
FText FMainFrameModule::MakeDeveloperTools::Local::GetStallCountAsString()
```

AST · строки 802–805

```
804 Возвращает FText::AsNumber(UE::FStallDetectorStats::TotalTriggeredCount.Get())
```

<a id="sym-1056110"></a>

## FMainFrameModule::MakeDeveloperTools::Local::OpenVideo

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 808 · function

```
void FMainFrameModule::MakeDeveloperTools::Local::OpenVideo(FString SourceFilePath)
```

AST · строки 808–811

```
810 Вызывает FPlatformProcess::ExploreFolder( *( FPaths::GetPath(SourceFilePath) ) )
```

<a id="sym-1056111"></a>

## FMainFrameModule::MakeDeveloperTools::Local::ShouldShowFrameRateAndMemory

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 814 · function

```
EVisibility FMainFrameModule::MakeDeveloperTools::Local::ShouldShowFrameRateAndMemory()
```

AST · строки 814–817

```
816 Возвращает GetDefault<UEditorPerformanceSettings>()->bShowFrameRateAndMemory ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1056112"></a>

## FMainFrameModule::MakeDeveloperTools::Local::AddSlot

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 819 · function

```
void FMainFrameModule::MakeDeveloperTools::Local::AddSlot(TSharedRef<SHorizontalBox> & HorizontalBox,const FSlateFontInfo & LabelFont,const FSlateFontInfo & ValueFont,const FMainFrameDeveloperTool & DeveloperTool)
```

AST · строки 819–846

```
821 Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(DeveloperTool.Visibility) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(DeveloperTool.Label) .Font(LabelFont) .ColorAndOpacity(FLinearColor(0.3f, 0.3f, 0.3f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(DeveloperTool.Value) .Font(ValueFont) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ] ]
```

<a id="sym-1056113"></a>

## FMainFrameModule::SetLevelNameForWindowTitle

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 921 · function

```
void FMainFrameModule::SetLevelNameForWindowTitle(const FString & InLevelFileName)
```

AST · строки 921–926

```
923 Записывает в LoadedLevelName значение (InLevelFileName.Len() > 0) ? FPaths::GetBaseFilename(InLevelFileName) : NSLOCTEXT("UnrealEd", "Untitled", "Untitled" ).ToString()
```

<a id="sym-1056114"></a>

## FMainFrameModule::SetApplicationTitleOverride

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 928 · function

```
void FMainFrameModule::SetApplicationTitleOverride(const FText & NewOverriddenApplicationTitle)
```

Выполняет присваивание OverriddenWindowTitle из NewOverriddenApplicationTitle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 928–931

```
930 Записывает в OverriddenWindowTitle значение NewOverriddenApplicationTitle
```

<a id="sym-1056115"></a>

## FMainFrameModule::ShowProjectBrowser

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 938 · function

```
void FMainFrameModule::ShowProjectBrowser(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

AST · строки 938–947

```
940 Если (ShowProjectBrowserOverride.IsBound())
942   Вызывает ShowProjectBrowserOverride.Execute(bAllowProjectOpening, bAllowProjectCreate)
943   Завершает вызов без значения
946 Вызывает FMainFrameActionCallbacks::NewProject(bAllowProjectOpening, bAllowProjectCreate)
```

<a id="sym-1056116"></a>

## FMainFrameModule::StartupModule

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 949 · function

```
void FMainFrameModule::StartupModule()
```

AST · строки 949–995

```
951 Записывает в bDelayedShowMainFrame значение false
952 Записывает в bRecreatingDefaultMainFrame значение false
954 Записывает в MRUFavoritesList значение NULL
956 Вызывает ProjectDialogProvider.Register()
957 Вызывает HomeScreenProvider.Register()
959 Вызывает ensureMsgf(!IsRunningGame(), TEXT("The MainFrame module should only be loaded when running the editor.  Code that extends the editor, adds menu items, etc... should not run when running in -game mode or in a non-WITH_EDITOR build"))
960 Записывает в MainFrameHandler значение MakeShareable(new FMainFrameHandler)
962 Вызывает FGenericCommands::Register()
963 Вызывает FMainFrameCommands::Register()
966 Вызывает FInputBindingManager::Get().RegisterCommandList(FMainFrameCommands::Get().GetContextName(), FMainFrameCommands::ActionList)
968 Вызывает SetLevelNameForWindowTitle(TEXT(""))
971 Объявляет — IHotReloadModule& HotReloadModule = IHotReloadModule::Get();
972 Вызывает HotReloadModule.OnModuleCompilerStarted().AddRaw( this, &FMainFrameModule::HandleLevelEditorModuleCompileStarted )
973 Вызывает HotReloadModule.OnModuleCompilerFinished().AddRaw( this, &FMainFrameModule::HandleLevelEditorModuleCompileFinished )
974 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw( this, &FMainFrameModule::HandleReloadFinished )
976 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
977 Вызывает SourceCodeAccessModule.OnLaunchingCodeAccessor().AddRaw( this, &FMainFrameModule::HandleCodeAccessorLaunching )
978 Вызывает SourceCodeAccessModule.OnDoneLaunchingCodeAccessor().AddRaw( this, &FMainFrameModule::HandleCodeAccessorLaunched )
979 Вызывает SourceCodeAccessModule.OnOpenFileFailed().AddRaw( this, &FMainFrameModule::HandleCodeAccessorOpenFileFailed )
982 Если (UE::Editor::HomeScreen::IsHomeScreenEnabled())
984   Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner( "HomeScreen", FOnSpawnTab::CreateRaw(this, &FMainFrameModule::SpawnHomeScreenWindow)) .SetAutoGenerateMenuEntry(false) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetDisplayName(FText::GetEmpty())
991 Записывает в ModuleCompileStartTime значение 0.0f
994 Вызывает FLayoutSaveRestore::MigrateConfig(GEditorPerProjectIni, GEditorLayoutIni)
```

<a id="sym-1056117"></a>

## FMainFrameModule::ShutdownModule

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 998 · function

```
void FMainFrameModule::ShutdownModule()
```

AST · строки 998–1037

```
1000 Вызывает ClearDelayedShowMainFrameDelegate()
1003 Объявляет — TSharedPtr< SWindow > ParentWindow( GetParentWindow() );
1004 Если ( ParentWindow.IsValid() )
1006   Вызывает ParentWindow->DestroyWindowImmediately()
1009 Вызывает MainFrameHandler.Reset()
1011 Вызывает FMainFrameCommands::Unregister()
1013 Если ( IHotReloadModule::IsAvailable() )
1015   Объявляет — IHotReloadModule& HotReloadModule = IHotReloadModule::Get();
1016   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll( this )
1017   Вызывает HotReloadModule.OnModuleCompilerStarted().RemoveAll( this )
1018   Вызывает HotReloadModule.OnModuleCompilerFinished().RemoveAll( this )
1021 Если (FModuleManager::Get().IsModuleLoaded("SourceCodeAccess"))
1023   Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::GetModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1024   Вызывает SourceCodeAccessModule.OnLaunchingCodeAccessor().RemoveAll( this )
1025   Вызывает SourceCodeAccessModule.OnDoneLaunchingCodeAccessor().RemoveAll( this )
1026   Вызывает SourceCodeAccessModule.OnOpenFileFailed().RemoveAll( this )
1030 Вызывает HomeScreenTabManager.Reset()
1033 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(TEXT("HomeScreen"))
1035 Вызывает ProjectDialogProvider.UnRegister()
1036 Вызывает HomeScreenProvider.UnRegister()
```

<a id="sym-1056118"></a>

## FMainFrameModule::HandleResizeMainFrameCommand

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1040 · function

```
void FMainFrameModule::HandleResizeMainFrameCommand(const TArray<FString> & Args)
```

AST · строки 1040–1054

```
1042 Если (Args.Num() == 2)
1044   Объявляет — FVector2D Size;
1045   Записывает в Size.X значение FPlatformString::Atof(*Args[0])
1046   Записывает в Size.Y значение FPlatformString::Atof(*Args[1])
1048   Если (Size.X > 0 && Size.Y > 0)
1050     Вызывает FGlobalTabmanager::Get()->GetRootWindow()->ReshapeWindow(FGlobalTabmanager::Get()->GetRootWindow()->GetPositionInScreen(), Size)
```

<a id="sym-1056119"></a>

## FMainFrameModule::HandleLevelEditorModuleCompileStarted

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1059 · function

```
void FMainFrameModule::HandleLevelEditorModuleCompileStarted(bool bIsAsyncCompile)
```

AST · строки 1059–1090

```
1061 Записывает в ModuleCompileStartTime значение FPlatformTime::Seconds()
1063 Если (CompileNotificationPtr.IsValid())
1065   Вызывает CompileNotificationPtr.Pin()->ExpireAndFadeout()
1068 Если ( GEditor )
1070   Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileStart_Cue.CompileStart_Cue"))
1073 Объявляет — FNotificationInfo Info( NSLOCTEXT("MainFrame", "RecompileInProgress", "Compiling C++ Code") );
1074 Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("LevelEditor.RecompileGameCode"))
1075 Записывает в Info.ExpireDuration значение 5.0f
1076 Записывает в Info.bFireAndForget значение false
1079 Если (bIsAsyncCompile)
1081   Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("CancelC++Compilation", "Cancel"), FText(), FSimpleDelegate::CreateRaw(this, &FMainFrameModule::OnCancelCodeCompilationClicked)))
1084 Записывает в CompileNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
1086 Если (CompileNotificationPtr.IsValid())
1088   Вызывает CompileNotificationPtr.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1056120"></a>

## FMainFrameModule::OnCancelCodeCompilationClicked

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1092 · function

```
void FMainFrameModule::OnCancelCodeCompilationClicked()
```

AST · строки 1092–1095

```
1094 Вызывает IHotReloadModule::Get().RequestStopCompilation()
```

<a id="sym-1056121"></a>

## FMainFrameModule::HandleLevelEditorModuleCompileFinished

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1097 · function

```
void FMainFrameModule::HandleLevelEditorModuleCompileFinished(const FString & LogDump,ECompilationResult::Type CompilationResult,bool bShowLog)
```

AST · строки 1097–1166

```
1101 Объявляет — const float ModuleCompileDuration = (float)(FPlatformTime::Seconds() - ModuleCompileStartTime);
1102 Вызывает UE_LOGF(LogMainFrame, Log, "MainFrame: Module compiling took %.3f seconds", ModuleCompileDuration)
1104 Если ( FEngineAnalytics::IsAvailable() )
1106   Объявляет — TArray< FAnalyticsEventAttribute > CompileAttribs;
1107   Вызывает CompileAttribs.Add(FAnalyticsEventAttribute(TEXT("Duration"), FString::Printf(TEXT("%.3f"), ModuleCompileDuration)))
1108   Вызывает CompileAttribs.Add(FAnalyticsEventAttribute(TEXT("Result"), ECompilationResult::ToString(CompilationResult)))
1109   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Modules.Recompile"), CompileAttribs)
1113 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = CompileNotificationPtr.Pin();
1115 Если (NotificationItem.IsValid())
1117   Если (!ECompilationResult::Failed(CompilationResult))
1119     Если ( GEditor )
1121       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileSuccess_Cue.CompileSuccess_Cue"))
1124     Вызывает NotificationItem->SetText(NSLOCTEXT("MainFrame", "RecompileComplete", "Compile Complete!"))
1125     Вызывает NotificationItem->SetExpireDuration( 5.0f )
1126     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
1128   Иначе
1130     Операция — struct Local { static void ShowCompileLog() { FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog"); MessageLogModule.OpenMessageLog(FCompilerResultsLog::GetLogName()); } }
1139     Если ( GEditor )
1141       Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
1144     Если (CompilationResult == ECompilationResult::FailedDueToHeaderChange)
1146       Вызывает NotificationItem->SetText(NSLOCTEXT("MainFrame", "RecompileFailedDueToHeaderChange", "Compile failed due to the header changes. Close the editor and recompile project in IDE to apply changes."))
1148     Иначе
1148       Если (CompilationResult == ECompilationResult::Canceled)
1150         Вызывает NotificationItem->SetText(NSLOCTEXT("MainFrame", "RecompileCanceled", "Compile Canceled!"))
1152       Иначе
1154         Вызывает NotificationItem->SetText(NSLOCTEXT("MainFrame", "RecompileFailed", "Compile Failed!"))
1157     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
1158     Вызывает NotificationItem->SetHyperlink(FSimpleDelegate::CreateStatic(&Local::ShowCompileLog))
1159     Вызывает NotificationItem->SetExpireDuration(30.0f)
1162   Вызывает NotificationItem->ExpireAndFadeout()
1164   Вызывает CompileNotificationPtr.Reset()
```

<a id="sym-1056122"></a>

## FMainFrameModule::HandleLevelEditorModuleCompileFinished::Local::ShowCompileLog

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1132 · function

```
void FMainFrameModule::HandleLevelEditorModuleCompileFinished::Local::ShowCompileLog()
```

AST · строки 1132–1136

```
1134 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
1135 Вызывает MessageLogModule.OpenMessageLog(FCompilerResultsLog::GetLogName())
```

<a id="sym-1056123"></a>

## FMainFrameModule::HandleReloadFinished

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1169 · function

```
void FMainFrameModule::HandleReloadFinished(EReloadCompleteReason Reason)
```

AST · строки 1169–1191

```
1173 Если ( Reason == EReloadCompleteReason::HotReloadAutomatic )
1175   Объявляет — FNotificationInfo Info( LOCTEXT("HotReloadFinished", "Hot Reload Complete!") );
1176   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("LevelEditor.RecompileGameCode"))
1177   Записывает в Info.FadeInDuration значение 0.1f
1178   Записывает в Info.FadeOutDuration значение 0.5f
1179   Записывает в Info.ExpireDuration значение 1.5f
1180   Записывает в Info.bUseThrobber значение false
1181   Записывает в Info.bUseSuccessFailIcons значение true
1182   Записывает в Info.bUseLargeFont значение true
1183   Записывает в Info.bFireAndForget значение false
1184   Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
1185   Объявляет — auto NotificationItem = FSlateNotificationManager::Get().AddNotification( Info );
1186   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
1187   Вызывает NotificationItem->ExpireAndFadeout()
1189   Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileSuccess_Cue.CompileSuccess_Cue"))
```

<a id="sym-1056124"></a>

## FMainFrameModule::HandleCodeAccessorLaunched

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1194 · function

```
void FMainFrameModule::HandleCodeAccessorLaunched(const bool WasSuccessful)
```

AST · строки 1194–1217

```
1196 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = CodeAccessorNotificationPtr.Pin();
1198 Если (NotificationItem.IsValid())
1200   Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1201   Объявляет — const FText AccessorNameText = SourceCodeAccessModule.GetAccessor().GetNameText();
1203   Если (WasSuccessful)
1205     Вызывает NotificationItem->SetText( FText::Format(LOCTEXT("CodeAccessorLoadComplete", "{0} loaded!"), AccessorNameText) )
1206     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
1208   Иначе
1210     Вызывает NotificationItem->SetText( FText::Format(LOCTEXT("CodeAccessorLoadFailed", "{0} failed to launch!"), AccessorNameText) )
1211     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
1214   Вызывает NotificationItem->ExpireAndFadeout()
1215   Вызывает CodeAccessorNotificationPtr.Reset()
```

<a id="sym-1056125"></a>

## FMainFrameModule::HandleCodeAccessorLaunching

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1220 · function

```
void FMainFrameModule::HandleCodeAccessorLaunching()
```

AST · строки 1220–1235

```
1222 Если (CodeAccessorNotificationPtr.IsValid())
1224   Вызывает CodeAccessorNotificationPtr.Pin()->ExpireAndFadeout()
1227 Объявляет — ISourceCodeAccessModule& SourceCodeAccessModule = FModuleManager::LoadModuleChecked<ISourceCodeAccessModule>("SourceCodeAccess");
1228 Объявляет — const FText AccessorNameText = SourceCodeAccessModule.GetAccessor().GetNameText();
1230 Объявляет — FNotificationInfo Info( FText::Format(LOCTEXT("CodeAccessorLoadInProgress", "Loading {0}"), AccessorNameText) );
1231 Записывает в Info.bFireAndForget значение false
1233 Записывает в CodeAccessorNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
1234 Вызывает CodeAccessorNotificationPtr.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-1056126"></a>

## FMainFrameModule::SpawnHomeScreenWindow

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1237 · function

```
TSharedRef<SDockTab> FMainFrameModule::SpawnHomeScreenWindow(const FSpawnTabArgs & InArgs)
```

AST · строки 1237–1282

```
1239 Объявляет — TSharedRef<SDockTab> HomeScreenTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab) // Assign a display name that will be used when switching tabs with the ctrl + tab feature to remove this tab from the list .Label(IMainFrameModule::GetHomeScreenTabLabel()) .IconColor(FStyleColors::White.GetSpecifiedColor()) .ContentPadding(FMargin(0));
1247 Записывает в HomeScreenTabManager значение FGlobalTabmanager::Get()->NewTabManager(HomeScreenTab)
1248 Вызывает HomeScreenTabManager->SetAllowWindowMenuBar(true)
1249 Объявляет — FToolMenuContext EmptyContext;
1250 Вызывает FMainFrameModule::Get().MakeMainMenu(HomeScreenTabManager, "HomeScreen.MainMenu", EmptyContext)
1251 Вызывает HomeScreenTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([this] (TSharedRef<SDockTab>) { HomeScreenTabManager.Reset(); }))
1253 Вызывает HomeScreenTab->SetTabIcon(FAppStyle::Get().GetBrush("HomeScreen.Home"))
1255 Объявляет — TArray<IHomeScreenProvider*> HomeScreenProviders = IModularFeatures::Get().GetModularFeatureImplementations<IHomeScreenProvider>(IHomeScreenProvider::GetModularFeatureName());
1256 Объявляет — IHomeScreenProvider* ActiveProvider = nullptr;
1257 Перебор — for (IHomeScreenProvider* Provider : HomeScreenProviders)
1259   Если (Provider && Provider->IsRequestingHomeScreenPageControl())
1261     Если (!ActiveProvider || Provider->GetHomeScreenPriority() > ActiveProvider->GetHomeScreenPriority())
1263       Записывает в ActiveProvider значение Provider
1268 Объявляет — TSharedPtr<SWidget> HomeScreenWidget;
1269 Если (ActiveProvider)
1271   Записывает в HomeScreenWidget значение CreateHomeScreenWidget(HomeScreenTab, ActiveProvider->GetHomeScreenWidgetSettings())
1273 Иначе
1275   Записывает в HomeScreenWidget значение CreateHomeScreenWidget(HomeScreenTab)
1279 Вызывает HomeScreenTab->SetContent(HomeScreenWidget.ToSharedRef())
1281 Возвращает HomeScreenTab
```

<a id="sym-1056127"></a>

## FMainFrameModule::SpawnHomeScreenWindow::__anond56b9dab0602

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1251 · function

```
FMainFrameModule::SpawnHomeScreenWindow::__anond56b9dab0602(TSharedRef<SDockTab>)
```

Лямбда AST · строки 1251–1251

```
1251 Захват лямбды — [this]
1251 Вызывает HomeScreenTabManager.Reset()
```

<a id="sym-1056128"></a>

## FMainFrameModule::CreateHomeScreenWidget

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1284 · function

```
TSharedRef<SWidget> FMainFrameModule::CreateHomeScreenWidget(const TSharedPtr<SDockTab> & InParentDockTab,FHomeScreenWidgetSettings InSettings)
```

AST · строки 1284–1293

```
1286 Возвращает SNew(SHomeScreen) .SectionLinks(InSettings.SectionLinks) .ResourceCommunityEntries(InSettings.ResourcesEntries) .AlwaysShowRecentList(InSettings.bAlwaysShowRecentList) .RecentProjectList(InSettings.RecentProjectListWidget) .UnrealLogoBrush(InSettings.UnrealLogoBrush) .OnGetStartupSetting(InSettings.OnGetStartupSetting)
```

<a id="sym-1056129"></a>

## FMainFrameModule::HandleCodeAccessorOpenFileFailed

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1295 · function

```
void FMainFrameModule::HandleCodeAccessorOpenFileFailed(const FString & Filename)
```

AST · строки 1295–1300

```
1297 Объявляет — auto* Info = new FNotificationInfo(FText::Format(LOCTEXT("FileNotFound", "Could not find code file, {0}"), FText::FromString(Filename)));
1298 Записывает в Info->ExpireDuration значение 3.0f
1299 Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
```

<a id="sym-1056130"></a>

## FMainFrameModule::DestroyRegularAndNonRootWindows

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1302 · function

```
void FMainFrameModule::DestroyRegularAndNonRootWindows(TArray<TSharedRef<SWindow>> InWindowsToDestroy) const
```

AST · строки 1302–1333

```
1305 Если (IsWindowInitialized())
1308   Объявляет — TSharedRef<SWindow> RootWindow = GetParentWindow().ToSharedRef();
1312   Цикл — for (int32 WindowIndex = InWindowsToDestroy.Num() -1; WindowIndex >= 0; --WindowIndex)
1315     Если (InWindowsToDestroy[WindowIndex] == RootWindow)
1317       Переходит к следующей итерации — continue;
1321     Объявляет — const bool bIsRegularWindow = InWindowsToDestroy[WindowIndex]->IsRegularWindow();
1322     Если (!bIsRegularWindow)
1324       Переходит к следующей итерации — continue;
1327     Вызывает InWindowsToDestroy[WindowIndex]->RequestDestroyWindow()
1331   Вызывает FSlateApplication::Get().DestroyWindowsImmediately()
```

<a id="sym-1056131"></a>

## FMainFrameModule::RegisterHomeScreenFileMenu

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1335 · function

```
void FMainFrameModule::RegisterHomeScreenFileMenu()
```

AST · строки 1335–1349

```
1337 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1338 Объявляет — UToolMenu* FileMenu = ToolMenus->RegisterMenu("HomeScreen.MainMenu.File");
1340 Объявляет — FToolMenuSection& ProjectSection = FileMenu->AddSection("FileProject", LOCTEXT("ProjectHeading", "Project"));
1341 Вызывает ProjectSection.AddMenuEntry(FMainFrameCommands::Get().NewProject)
1342 Вызывает ProjectSection.AddMenuEntry(FMainFrameCommands::Get().OpenProject)
1344 Ветка препроцессора — #if !PLATFORM_MAC // Handled by app's menu in menu bar
1345   Объявляет — FToolMenuSection& ExitSection = FileMenu->AddSection("Exit", LOCTEXT("Exit", "Exit"), FToolMenuInsert("FileProject", EToolMenuInsertType::After));
1346   Вызывает ExitSection.AddSeparator("Exit")
1347   Вызывает ExitSection.AddMenuEntry(FMainFrameCommands::Get().Exit)
```

<a id="sym-1056132"></a>

## FMainFrameModule::RegisterHomeScreenEditMenu

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1351 · function

```
void FMainFrameModule::RegisterHomeScreenEditMenu()
```

AST · строки 1351–1411

```
1353 Объявляет — UToolMenu* EditMenu = UToolMenus::Get()->RegisterMenu("HomeScreen.MainMenu.Edit");
1354 Объявляет — FToolMenuSection& Section = EditMenu->AddSection("Configuration", LOCTEXT("ConfigurationHeading", "Configuration"));
1355 Если (GetDefault<UEditorStyleSettings>()->bExpandConfigurationMenus)
1357   Вызывает Section.AddSubMenu( "EditorPreferencesSubMenu", LOCTEXT("EditorPreferencesSubMenuLabel", "Editor Preferences"), LOCTEXT("EditorPreferencesSubMenuToolTip", "Configure the behavior and features of this Editor"), FNewToolMenuDelegate::CreateStatic(&FSettingsMenu::MakeMenu, FName("Editor")), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon") )
1366   Вызывает Section.AddSubMenu( "ProjectSettingsSubMenu", LOCTEXT("ProjectSettingsSubMenuLabel", "Project Settings"), LOCTEXT("ProjectSettingsSubMenuToolTip", "Change the settings of the currently loaded project"), FNewToolMenuDelegate::CreateStatic(&FSettingsMenu::MakeMenu, FName("Project")), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon") )
1375 Иначе
1377   Ветка препроцессора — #if !PLATFORM_MAC // Handled by app's menu in menu bar
1379     Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
1380     Объявляет — FName CategoryName;
1381     Объявляет — FName SectionName;
1382     Вызывает MainFrame.GetEditorSettingsDefaultSelectionOverride(CategoryName, SectionName)
1384     Если (CategoryName.IsNone())
1386       Записывает в CategoryName значение FName("General")
1388     Если (SectionName.IsNone())
1390       Записывает в SectionName значение FName("Appearance")
1393     Вызывает Section.AddMenuEntry( "EditorPreferencesMenu", LOCTEXT("EditorPreferencesMenuLabel", "Editor Preferences..."), LOCTEXT("EditorPreferencesMenuToolTip", "Configure the behavior and features of the Unreal Editor."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon"), FUIAction(FExecuteAction::CreateStatic(&FSettingsMenu::OpenSettings, FName("Editor"), CategoryName, SectionName)) )
1403   Вызывает Section.AddMenuEntry( "ProjectSettingsMenu", LOCTEXT("ProjectSettingsMenuLabel", "Project Settings..."), LOCTEXT("ProjectSettingsMenuToolTip", "Change the settings of the currently loaded project."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon"), FUIAction(FExecuteAction::CreateStatic(&FSettingsMenu::OpenSettings, FName("Project"), FName("Project"), FName("General"))) )
```

<a id="sym-1056133"></a>

## FMainFrameModule::RegisterHomeScreenHelpMenu

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1413 · function

```
void FMainFrameModule::RegisterHomeScreenHelpMenu()
```

AST · строки 1413–1417

```
1415 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1416 Вызывает ToolMenus->RegisterMenu("HomeScreen.MainMenu.Help", "MainFrame.MainMenu.Help", EMultiBoxType::Menu)
```

<a id="sym-1056134"></a>

## __anond56b9dab0702

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1419 · function

```
__anond56b9dab0702
```

Лямбда AST · строки 1419–1460

```
1419 Захват лямбды — []
1420 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([] () { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenus* ToolMenus = UToolMenus::Get(); static const FName HomeScreenMainMenu("HomeScreen.MainMenu"); if (!ToolMenus->IsMenuRegistered(HomeScreenMainMenu)) { UToolMenu* HomeScreenMenuBar = UToolMenus::Get()->RegisterMenu(HomeScreenMainMenu, NAME_None, EMultiBoxType::MenuBar); RegisterHomeScreenFileMenu(); RegisterHomeScreenEditMenu(); RegisterHomeScreenHelpMenu(); HomeScreenMenuBar->StyleName = FName(TEXT("WindowMenuBar")); HomeScreenMenuBar->AddSubMenu( "HomeScreen", NAME_None, "File", LOCTEXT("FileMenu", "File"), LOCTEXT("FileMenu_ToolTip", "Open the file menu") ); HomeScreenMenuBar->AddSubMenu( "HomeScreen", NAME_None, "Edit", LOCTEXT("EditMenu", "Edit"), LOCTEXT("EditMenu_ToolTip", "Open the edit menu") ); HomeScreenMenuBar->AddSubMenu( "HomeScreen", NAME_None, "Help", LOCTEXT("HelpMenu", "Help"), LOCTEXT("HelpMenu_ToolTip", "Open the help menu") ); } }))
```

<a id="sym-1056135"></a>

## __anond56b9dab0702::__anond56b9dab0802

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1421 · function

```
__anond56b9dab0702::__anond56b9dab0802()
```

Лямбда AST · строки 1421–1459

```
1420 Захват лямбды — []
1422 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
1423 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1424 Объявляет — static const FName HomeScreenMainMenu("HomeScreen.MainMenu");
1425 Если (!ToolMenus->IsMenuRegistered(HomeScreenMainMenu))
1427   Объявляет — UToolMenu* HomeScreenMenuBar = UToolMenus::Get()->RegisterMenu(HomeScreenMainMenu, NAME_None, EMultiBoxType::MenuBar);
1429   Вызывает RegisterHomeScreenFileMenu()
1430   Вызывает RegisterHomeScreenEditMenu()
1431   Вызывает RegisterHomeScreenHelpMenu()
1433   Записывает в HomeScreenMenuBar->StyleName значение FName(TEXT("WindowMenuBar"))
1435   Вызывает HomeScreenMenuBar->AddSubMenu( "HomeScreen", NAME_None, "File", LOCTEXT("FileMenu", "File"), LOCTEXT("FileMenu_ToolTip", "Open the file menu") )
1443   Вызывает HomeScreenMenuBar->AddSubMenu( "HomeScreen", NAME_None, "Edit", LOCTEXT("EditMenu", "Edit"), LOCTEXT("EditMenu_ToolTip", "Open the edit menu") )
1451   Вызывает HomeScreenMenuBar->AddSubMenu( "HomeScreen", NAME_None, "Help", LOCTEXT("HelpMenu", "Help"), LOCTEXT("HelpMenu_ToolTip", "Open the help menu") )
```

<a id="sym-1056136"></a>

## IMPLEMENT_MODULE

Source/Editor/MainFrame/Private/MainFrameModule.cpp, строка 1465 · prototype

```
IMPLEMENT_MODULE(FMainFrameModule,MainFrame)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1056137"></a>

## FEditorHomeScreenProvider::Register

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 24 · prototype

```
void FEditorHomeScreenProvider::Register()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056087)

<a id="sym-1056138"></a>

## FEditorHomeScreenProvider::UnRegister

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 25 · prototype

```
void FEditorHomeScreenProvider::UnRegister()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056088)

<a id="sym-1056139"></a>

## FEditorHomeScreenProvider::IsRequestingHomeScreenPageControl

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 28 · prototype

```
bool FEditorHomeScreenProvider::IsRequestingHomeScreenPageControl() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056089)

Комментарий исходника

```
~ Begin IHomeScreenProvider interface
```

<a id="sym-1056140"></a>

## FEditorHomeScreenProvider::GetHomeScreenPriority

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 29 · prototype

```
int32 FEditorHomeScreenProvider::GetHomeScreenPriority()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056090)

<a id="sym-1056141"></a>

## FEditorHomeScreenProvider::GetHomeScreenWidgetSettings

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 30 · prototype

```
FHomeScreenWidgetSettings FEditorHomeScreenProvider::GetHomeScreenWidgetSettings() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056091)

<a id="sym-1056142"></a>

## FProjectDialogProvider::Register

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 41 · prototype

```
void FProjectDialogProvider::Register()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056092)

<a id="sym-1056143"></a>

## FProjectDialogProvider::UnRegister

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 42 · prototype

```
void FProjectDialogProvider::UnRegister()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056093)

<a id="sym-1056144"></a>

## FProjectDialogProvider::IsRequestingMainFrameControl

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 45 · prototype

```
bool FProjectDialogProvider::IsRequestingMainFrameControl() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056094)

Комментарий исходника

```
~ Begin IEditorMainFrameProvider interface
```

<a id="sym-1056145"></a>

## FProjectDialogProvider::GetDesiredWindowConfiguration

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 46 · prototype

```
FMainFrameWindowOverrides FProjectDialogProvider::GetDesiredWindowConfiguration() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056095)

<a id="sym-1056146"></a>

## FProjectDialogProvider::CreateMainFrameContentWidget

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 47 · prototype

```
TSharedRef<SWidget> FProjectDialogProvider::CreateMainFrameContentWidget() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056096)

<a id="sym-1056147"></a>

## FMainFrameModule::CreateDefaultMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 61 · prototype

```
void FMainFrameModule::CreateDefaultMainFrame(const bool bStartImmersive,const bool bStartPIE)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056097)

<a id="sym-1056148"></a>

## FMainFrameModule::RecreateDefaultMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 62 · prototype

```
void FMainFrameModule::RecreateDefaultMainFrame(const bool bStartImmersive,const bool bStartPIE)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056098)

<a id="sym-1056149"></a>

## FMainFrameModule::ReconstructDefaultMainFrameContent

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 63 · prototype

```
void FMainFrameModule::ReconstructDefaultMainFrameContent(const bool bStartImmersive,const bool bStartPIE)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056099)

<a id="sym-1056150"></a>

## FMainFrameModule::CreateDefaultMainFrameAuxiliary

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 70 · prototype

```
void FMainFrameModule::CreateDefaultMainFrameAuxiliary(const bool bStartImmersive,const bool bStartPIE,const bool bIsBeingRecreated,const bool bIsJustCreatingContent=false)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056100)

Комментарий исходника

```
Shared code between CreateDefaultMainFrame and RecreateDefaultMainFrame
@param bIsBeingRecreated False if it is being called by first time (CreateDefaultMainFrame), and true if it is being recreated (RecreateDefaultMainFrame). If recreated, it will also display 
@param bIsJustCreatingContent False if it is being called by first time (CreateDefaultMainFrame), and true if the content is being reconstructed (ReconstructDefaultMainFrameContent).
```

<a id="sym-1056151"></a>

## FMainFrameModule::IsRecreatingDefaultMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 73 · prototype

```
bool FMainFrameModule::IsRecreatingDefaultMainFrame() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056102)

<a id="sym-1056152"></a>

## FMainFrameModule::MakeMainMenu

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 74 · prototype

```
TSharedRef<SWidget> FMainFrameModule::MakeMainMenu(const TSharedPtr<FTabManager> & TabManager,const FName MenuName,FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056103)

<a id="sym-1056153"></a>

## FMainFrameModule::MakeDeveloperTools

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 77 · prototype

```
TSharedRef<SWidget> FMainFrameModule::MakeDeveloperTools(const TArray<FMainFrameDeveloperTool> & AdditionalTools) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056104)

<a id="sym-1056154"></a>

## FMainFrameModule::IsWindowInitialized

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 79 · function

```
bool FMainFrameModule::IsWindowInitialized() const
```

AST · строки 79–82

```
81 Возвращает MainFrameHandler->GetParentWindow().IsValid()
```

<a id="sym-1056155"></a>

## FMainFrameModule::GetParentWindow

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 84 · function

```
TSharedPtr<SWindow> FMainFrameModule::GetParentWindow() const
```

Возвращает результат MainFrameHandler->GetParentWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает MainFrameHandler->GetParentWindow()
```

<a id="sym-1056156"></a>

## FMainFrameModule::SetMainTab

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 89 · function

```
void FMainFrameModule::SetMainTab(const TSharedRef<SDockTab> & MainTab)
```

Передаёт управление MainFrameHandler->SetMainTab с аргументами MainTab. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает MainFrameHandler->SetMainTab(MainTab)
```

<a id="sym-1056157"></a>

## FMainFrameModule::EnableTabClosedDelegate

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 94 · function

```
void FMainFrameModule::EnableTabClosedDelegate()
```

Передаёт управление MainFrameHandler->EnableTabClosedDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает MainFrameHandler->EnableTabClosedDelegate()
```

<a id="sym-1056158"></a>

## FMainFrameModule::DisableTabClosedDelegate

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 99 · function

```
void FMainFrameModule::DisableTabClosedDelegate()
```

Передаёт управление MainFrameHandler->DisableTabClosedDelegate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает MainFrameHandler->DisableTabClosedDelegate()
```

<a id="sym-1056159"></a>

## FMainFrameModule::RequestCloseEditor

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 104 · function

```
void FMainFrameModule::RequestCloseEditor()
```

AST · строки 104–116

```
106 Вызывает ClearDelayedShowMainFrameDelegate()
108 Если ( MainFrameHandler->CanCloseEditor() )
110   Вызывает MainFrameHandler->ShutDownEditor()
112 Иначе
114   Вызывает FUnrealEdMisc::Get().ClearPendingProjectName()
```

<a id="sym-1056160"></a>

## FMainFrameModule::SetLevelNameForWindowTitle

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 118 · prototype

```
void FMainFrameModule::SetLevelNameForWindowTitle(const FString & InLevelFileName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056113)

<a id="sym-1056161"></a>

## FMainFrameModule::GetLoadedLevelName

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 120 · function

```
FString FMainFrameModule::GetLoadedLevelName() const
```

AST · строки 120–123

```
122 Возвращает LoadedLevelName
```

<a id="sym-1056162"></a>

## FMainFrameModule::GetMainFrameCommandBindings

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 125 · function

```
TSharedRef<FUICommandList> & FMainFrameModule::GetMainFrameCommandBindings()
```

Границы Ctags · строки 125–128

```
127 Возвращает FMainFrameCommands::ActionList
```

<a id="sym-1056163"></a>

## FMainFrameModule::GetMRUFavoritesList

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 130 · function

```
class:FMainMRUFavoritesList * FMainFrameModule::GetMRUFavoritesList() const
```

AST · строки 130–133

```
132 Возвращает MRUFavoritesList
```

<a id="sym-1056164"></a>

## FMainFrameModule::GetApplicationTitle

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 135 · function

```
const FText FMainFrameModule::GetApplicationTitle(const bool bIncludeGameName) const
```

AST · строки 135–138

```
137 Возвращает OverriddenWindowTitle.IsEmpty() ? StaticGetApplicationTitle( bIncludeGameName ) : OverriddenWindowTitle
```

<a id="sym-1056165"></a>

## FMainFrameModule::SetApplicationTitleOverride

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 140 · prototype

```
void FMainFrameModule::SetApplicationTitleOverride(const FText & NewOverriddenApplicationTitle)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056114)

<a id="sym-1056166"></a>

## FMainFrameModule::ShowAboutWindow

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 142 · function

```
void FMainFrameModule::ShowAboutWindow() const
```

Передаёт управление FMainFrameActionCallbacks::AboutUnrealEd_Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает FMainFrameActionCallbacks::AboutUnrealEd_Execute()
```

<a id="sym-1056167"></a>

## FMainFrameModule::DECLARE_DERIVED_EVENT

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 147 · prototype

```
FMainFrameModule::DECLARE_DERIVED_EVENT(FMainFrameModule,IMainFrameModule::FMainFrameCreationFinishedEvent,FMainFrameCreationFinishedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1056168"></a>

## FMainFrameModule::OnMainFrameCreationFinished

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 148 · function

```
FMainFrameCreationFinishedEvent & FMainFrameModule::OnMainFrameCreationFinished()
```

Границы Ctags · строки 148–151

```
150 Возвращает MainFrameCreationFinishedEvent
```

<a id="sym-1056169"></a>

## FMainFrameModule::DECLARE_DERIVED_EVENT

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 153 · prototype

```
FMainFrameModule::DECLARE_DERIVED_EVENT(FMainFrameModule,IMainFrameModule::FMainFrameSDKNotInstalled,FMainFrameSDKNotInstalled)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1056170"></a>

## FMainFrameModule::OnMainFrameSDKNotInstalled

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 154 · function

```
FMainFrameSDKNotInstalled & FMainFrameModule::OnMainFrameSDKNotInstalled()
```

Границы Ctags · строки 154–157

```
156 Возвращает MainFrameSDKNotInstalled
```

<a id="sym-1056171"></a>

## FMainFrameModule::BroadcastMainFrameSDKNotInstalled

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 158 · function

```
void FMainFrameModule::BroadcastMainFrameSDKNotInstalled(const FString & PlatformName,const FString & DocLink)
```

Возвращает результат MainFrameSDKNotInstalled.Broadcast с аргументами PlatformName, DocLink. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает MainFrameSDKNotInstalled.Broadcast(PlatformName, DocLink)
```

<a id="sym-1056172"></a>

## FMainFrameModule::DECLARE_DERIVED_EVENT

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 163 · prototype

```
FMainFrameModule::DECLARE_DERIVED_EVENT(FMainFrameModule,IMainFrameModule::FMainFrameRequestResource,FMainFrameRequestResource)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1056173"></a>

## FMainFrameModule::OnMainFrameRequestResource

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 164 · function

```
FMainFrameRequestResource & FMainFrameModule::OnMainFrameRequestResource()
```

Границы Ctags · строки 164–167

```
166 Возвращает MainFrameRequestResource
```

<a id="sym-1056174"></a>

## FMainFrameModule::BroadcastMainFrameRequestResource

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 168 · function

```
void FMainFrameModule::BroadcastMainFrameRequestResource(const FString & Category,const FString & ResourceName)
```

Возвращает результат MainFrameRequestResource.Broadcast с аргументами Category, ResourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает MainFrameRequestResource.Broadcast(Category, ResourceName)
```

<a id="sym-1056175"></a>

## FMainFrameModule::EnableDelayedShowMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 173 · function

```
void FMainFrameModule::EnableDelayedShowMainFrame()
```

Выполняет присваивание bDelayedShowMainFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в bDelayedShowMainFrame значение true
```

<a id="sym-1056176"></a>

## FMainFrameModule::ShowDelayedMainFrame

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 178 · function

```
void FMainFrameModule::ShowDelayedMainFrame()
```

AST · строки 178–187

```
180 Записывает в bDelayedShowMainFrame значение false
182 Если (DelayedShowMainFrameDelegate.IsBound())
184   Вызывает DelayedShowMainFrameDelegate.Execute()
185   Вызывает ClearDelayedShowMainFrameDelegate()
```

<a id="sym-1056177"></a>

## FMainFrameModule::RegisterCanCloseEditor

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 189 · function

```
FDelegateHandle FMainFrameModule::RegisterCanCloseEditor(const FMainFrameCanCloseEditor & InDelegate)
```

AST · строки 189–192

```
191 Возвращает CanCloseEditorDelegates.Add_GetRef(InDelegate).GetHandle()
```

<a id="sym-1056178"></a>

## FMainFrameModule::UnregisterCanCloseEditor

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 194 · function

```
void FMainFrameModule::UnregisterCanCloseEditor(FDelegateHandle InHandle)
```

AST · строки 194–197

```
196 Вызывает CanCloseEditorDelegates.RemoveAll([InHandle](const FMainFrameCanCloseEditor& Delegate) { return Delegate.GetHandle() == InHandle; })
```

<a id="sym-1056179"></a>

## FMainFrameModule::UnregisterCanCloseEditor::__anonc31360100102

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 196 · function

```
FMainFrameModule::UnregisterCanCloseEditor::__anonc31360100102(const FMainFrameCanCloseEditor& Delegate)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [InHandle]
196 Возвращает Delegate.GetHandle() == InHandle
```

<a id="sym-1056180"></a>

## FMainFrameModule::ExecuteCanCloseEditorDelegates

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 199 · function

```
bool FMainFrameModule::ExecuteCanCloseEditorDelegates()
```

AST · строки 199–210

```
201 Перебор — for (const FMainFrameCanCloseEditor& It : CanCloseEditorDelegates)
203   Если (It.IsBound() && !It.Execute())
205     Возвращает false
209 Возвращает true
```

<a id="sym-1056181"></a>

## FMainFrameModule::SetEditorSettingsDefaultSelectionOverride

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 212 · function

```
void FMainFrameModule::SetEditorSettingsDefaultSelectionOverride(FName CategoryName=FName (),FName SectionName=FName ())
```

AST · строки 212–216

```
214 Записывает в EditorSettingsDefaultCategoryOverride значение CategoryName
215 Записывает в EditorSettingsDefaultSectionOverride значение SectionName
```

<a id="sym-1056182"></a>

## FMainFrameModule::GetEditorSettingsDefaultSelectionOverride

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 218 · function

```
void FMainFrameModule::GetEditorSettingsDefaultSelectionOverride(FName & OutCategoryName,FName & OutSectionName)
```

AST · строки 218–222

```
220 Записывает в OutCategoryName значение EditorSettingsDefaultCategoryOverride
221 Записывает в OutSectionName значение EditorSettingsDefaultSectionOverride
```

<a id="sym-1056183"></a>

## FMainFrameModule::ShowProjectBrowser

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 225 · prototype

```
void FMainFrameModule::ShowProjectBrowser(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056115)

Комментарий исходника

```
Opens the project browser in a new window
```

<a id="sym-1056184"></a>

## FMainFrameModule::RegisterShowProjectBrowserOverride

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 228 · function

```
FDelegateHandle FMainFrameModule::RegisterShowProjectBrowserOverride(const FShowProjectBrowser & InShowProjectBrowserOverride)
```

AST · строки 228–232

```
230 Записывает в ShowProjectBrowserOverride значение InShowProjectBrowserOverride
231 Возвращает ShowProjectBrowserOverride.GetHandle()
```

<a id="sym-1056185"></a>

## FMainFrameModule::UnregisterShowProjectBrowserOverride

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 235 · function

```
void FMainFrameModule::UnregisterShowProjectBrowserOverride(FDelegateHandle InHandle)
```

AST · строки 235–241

```
237 Если (ShowProjectBrowserOverride.GetHandle() == InHandle)
239   Записывает в ShowProjectBrowserOverride значение FShowProjectBrowser{}
```

<a id="sym-1056186"></a>

## FMainFrameModule::StartupModule

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 245 · prototype

```
void FMainFrameModule::StartupModule()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056116)

<a id="sym-1056187"></a>

## FMainFrameModule::ShutdownModule

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 246 · prototype

```
void FMainFrameModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056117)

<a id="sym-1056188"></a>

## FMainFrameModule::SupportsDynamicReloading

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 248 · function

```
bool FMainFrameModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–251

```
250 Возвращает true
```

<a id="sym-1056189"></a>

## FMainFrameModule::HandleResizeMainFrameCommand

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 253 · prototype

```
void FMainFrameModule::HandleResizeMainFrameCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056118)

<a id="sym-1056190"></a>

## FMainFrameModule::GetProjectBrowserWindowSize

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 258 · function

```
FVector2D FMainFrameModule::GetProjectBrowserWindowSize()
```

Возвращает результат FVector2D с аргументами 1206, 822. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает FVector2D(1206, 822)
```

<a id="sym-1056191"></a>

## FMainFrameModule::CreateHomeScreenWidget

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 261 · prototype

```
TSharedRef<SWidget> FMainFrameModule::CreateHomeScreenWidget(const TSharedPtr<SDockTab> & InParentTab,FHomeScreenWidgetSettings InSettings=FHomeScreenWidgetSettings ())
```

[Разбор связанной реализации](symbols-1057.md#sym-1056128)

Комментарий исходника

```
Create the home screen widget
```

<a id="sym-1056192"></a>

## FMainFrameModule::SpawnHomeScreenWindow

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 266 · prototype

```
TSharedRef<SDockTab> FMainFrameModule::SpawnHomeScreenWindow(const FSpawnTabArgs & InArgs)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056126)

Комментарий исходника

```
Spawns the home screen tab
```

<a id="sym-1056193"></a>

## FMainFrameModule::HandleLevelEditorModuleCompileStarted

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 269 · prototype

```
void FMainFrameModule::HandleLevelEditorModuleCompileStarted(bool bIsAsyncCompile)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056119)

Комментарий исходника

```
Handles the level editor module starting to recompile.
```

<a id="sym-1056194"></a>

## FMainFrameModule::OnCancelCodeCompilationClicked

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 272 · prototype

```
void FMainFrameModule::OnCancelCodeCompilationClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056120)

Комментарий исходника

```
Handles the user requesting the current compilation to be canceled
```

<a id="sym-1056195"></a>

## FMainFrameModule::HandleLevelEditorModuleCompileFinished

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 275 · prototype

```
void FMainFrameModule::HandleLevelEditorModuleCompileFinished(const FString & LogDump,ECompilationResult::Type CompilationResult,bool bShowLog)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056121)

Комментарий исходника

```
Handles the level editor module finishing to recompile.
```

<a id="sym-1056196"></a>

## FMainFrameModule::HandleReloadFinished

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 278 · prototype

```
void FMainFrameModule::HandleReloadFinished(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056123)

Комментарий исходника

```
Called when Reload completes
```

<a id="sym-1056197"></a>

## FMainFrameModule::HandleCodeAccessorLaunched

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 281 · prototype

```
void FMainFrameModule::HandleCodeAccessorLaunched(const bool WasSuccessful)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056124)

Комментарий исходника

```
Handles the code accessor having finished launching its editor
```

<a id="sym-1056198"></a>

## FMainFrameModule::HandleCodeAccessorOpenFileFailed

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 284 · prototype

```
void FMainFrameModule::HandleCodeAccessorOpenFileFailed(const FString & Filename)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056129)

Комментарий исходника

```
Handle an open file operation failing
```

<a id="sym-1056199"></a>

## FMainFrameModule::HandleCodeAccessorLaunching

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 287 · prototype

```
void FMainFrameModule::HandleCodeAccessorLaunching()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056125)

Комментарий исходника

```
Handles launching code accessor
```

<a id="sym-1056200"></a>

## FMainFrameModule::ClearDelayedShowMainFrameDelegate

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 290 · function

```
void FMainFrameModule::ClearDelayedShowMainFrameDelegate()
```

Передаёт управление DelayedShowMainFrameDelegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает DelayedShowMainFrameDelegate.Unbind()
```

<a id="sym-1056201"></a>

## FMainFrameModule::DestroyRegularAndNonRootWindows

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 296 · prototype

```
void FMainFrameModule::DestroyRegularAndNonRootWindows(TArray<TSharedRef<SWindow>> InWindowsToDestroy) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056130)

Комментарий исходника

```
Destroy the given array of windows if they are regular windows and not the root one
```

<a id="sym-1056202"></a>

## FMainFrameModule::RegisterHomeScreenFileMenu

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 299 · prototype

```
void FMainFrameModule::RegisterHomeScreenFileMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056131)

Комментарий исходника

```
Register HomeScreen file window menu
```

<a id="sym-1056203"></a>

## FMainFrameModule::RegisterHomeScreenEditMenu

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 302 · prototype

```
void FMainFrameModule::RegisterHomeScreenEditMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056132)

Комментарий исходника

```
Register HomeScreen edit window menu
```

<a id="sym-1056204"></a>

## FMainFrameModule::RegisterHomeScreenHelpMenu

Source/Editor/MainFrame/Private/MainFrameModule.h, строка 305 · prototype

```
void FMainFrameModule::RegisterHomeScreenHelpMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056133)

Комментарий исходника

```
Register HomeScreen help window menu
```

<a id="sym-1056205"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLayoutsMenu,Fatal,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1056206"></a>

## FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 59 · prototype

```
FString FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056225)

Комментарий исходника

```
Get LayoutsDirectory path
```

<a id="sym-1056207"></a>

## FPrivateLayoutsMenu::GetIniFilesInFolderInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 61 · prototype

```
TArray<FString> FPrivateLayoutsMenu::GetIniFilesInFolderInternal(const FString & InStringDirectory)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056226)

<a id="sym-1056208"></a>

## FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 63 · prototype

```
bool FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal(const FString & InSourceFilePath,const FString & InTargetFilePath,const FText & InWhatIsThis,const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues,const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields=false,const bool bShowSaveToast=false)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056227)

<a id="sym-1056209"></a>

## FPrivateLayoutsMenu::GetDisplayTextInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 67 · prototype

```
FText FPrivateLayoutsMenu::GetDisplayTextInternal(const FString & InString)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056229)

Комментарий исходника

```
Name into display text
```

<a id="sym-1056210"></a>

## FPrivateLayoutsMenu::GetTooltipTextInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 68 · prototype

```
FText FPrivateLayoutsMenu::GetTooltipTextInternal(const FText & InDisplayName,const FString & InLayoutFilePath,const FText & InLayoutName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056230)

<a id="sym-1056211"></a>

## FPrivateLayoutsMenu::DisplayLayoutsInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 70 · prototype

```
void FPrivateLayoutsMenu::DisplayLayoutsInternal(FToolMenuSection & InSection,const TArray<FString> & InLayoutIniFileNames,const FString & InLayoutsDirectory,const ELayoutsMenu InLayoutsMenu,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056231)

<a id="sym-1056212"></a>

## FPrivateLayoutsMenu::GetOriginalEditorLayoutIniFilePathInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 79 · prototype

```
const FString & FPrivateLayoutsMenu::GetOriginalEditorLayoutIniFilePathInternal()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056232)

Комментарий исходника

```
GetOriginalEditorLayoutIniFilePathInternal() and GetDuplicatedEditorLayoutIniFilePathInternal() are used because sometimes the layout saved is not the same than the one loaded, even
though the visual display and screenshot are 100% the same. In those cases, we still want to show the check mark in the load/save/remove menu indicating that the layout is the same
than the one in the loaded ini file, even though the actual files might not be exactly the same. In addition, this also helps when temporarily closing unrecognized tabs (i.e., the
ones that FTabManager::SpawnTab cannot recognized and keeps closed but still saves them in the layout).
```

<a id="sym-1056213"></a>

## FPrivateLayoutsMenu::GetDuplicatedEditorLayoutIniFilePathInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 81 · prototype

```
const FString & FPrivateLayoutsMenu::GetDuplicatedEditorLayoutIniFilePathInternal()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056233)

<a id="sym-1056214"></a>

## FPrivateLayoutsMenu::AreFilesIdenticalInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 83 · prototype

```
bool FPrivateLayoutsMenu::AreFilesIdenticalInternal(const FString & InFirstFileFullPath,const FString & InSecondFileFullPath)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056234)

<a id="sym-1056215"></a>

## FPrivateLayoutsMenu::RemoveTempEditorLayoutIniFilesInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 85 · prototype

```
void FPrivateLayoutsMenu::RemoveTempEditorLayoutIniFilesInternal()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056235)

<a id="sym-1056216"></a>

## FPrivateLayoutsMenu::IsLayoutCheckedInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 87 · prototype

```
bool FPrivateLayoutsMenu::IsLayoutCheckedInternal(const FString & InLayoutFullPath,const bool bCheckTempFileToo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056236)

<a id="sym-1056217"></a>

## FPrivateLayoutsMenu::GetProjectLayoutSectionName

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 89 · prototype

```
FText FPrivateLayoutsMenu::GetProjectLayoutSectionName()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056237)

<a id="sym-1056218"></a>

## FPrivateLayoutsMenu::MakeXLayoutsMenuInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 91 · prototype

```
void FPrivateLayoutsMenu::MakeXLayoutsMenuInternal(UToolMenu * InToolMenu,const ELayoutsMenu InLayoutsMenu)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056238)

<a id="sym-1056219"></a>

## FPrivateLayoutsMenu::CanChooseLayoutWhenReadInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 94 · prototype

```
bool FPrivateLayoutsMenu::CanChooseLayoutWhenReadInternal()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056239)

Комментарий исходника

```
Checks and returns whether the selected layout can be read (e.g., when loading layouts).
```

<a id="sym-1056220"></a>

## FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 97 · prototype

```
bool FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal(const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056240)

Комментарий исходника

```
Checks and returns whether the selected layout can be modified (e.g., when overriding or removing layouts).
```

<a id="sym-1056221"></a>

## FPrivateLayoutsMenu::SaveLayoutWithoutRemovingTempLayoutFiles

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 99 · prototype

```
void FPrivateLayoutsMenu::SaveLayoutWithoutRemovingTempLayoutFiles()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056241)

<a id="sym-1056222"></a>

## FPrivateLayoutsMenu::CheckAskUserToClosePIESIE

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 105 · prototype

```
bool FPrivateLayoutsMenu::CheckAskUserToClosePIESIE(const FText & InitialMessage)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056242)

Комментарий исходника

```
It simply checks whether PIE, SIE, or any Asset Editor is opened, and asks the user whether they want to continue closing them or cancel the Editor layout load
@return Whether we should continue loading the layout
```

<a id="sym-1056223"></a>

## FPrivateLayoutsMenu::SaveExportLayoutCommon

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 107 · prototype

```
void FPrivateLayoutsMenu::SaveExportLayoutCommon(const FString & InDefaultDirectory,const bool bMustBeSavedInDefaultDirectory,const FText & InWhatIsThis,const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056243)

<a id="sym-1056224"></a>

## FPrivateLayoutsMenu::GetNumberLayoutFiles

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 110 · prototype

```
int32 FPrivateLayoutsMenu::GetNumberLayoutFiles(const FString & InLayoutsDirectory)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056244)

<a id="sym-1056225"></a>

## FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 118 · function

```
FString FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 118–135

```
121 Объявляет — const FString LayoutsDirectory = ( InLayoutsType == FLayoutsMenu::ELayoutsType::Engine ? FPaths::EngineDefaultLayoutDir() : InLayoutsType == FLayoutsMenu::ELayoutsType::Project ? FPaths::EngineProjectLayoutDir() : InLayoutsType == FLayoutsMenu::ELayoutsType::User ? FPaths::EngineUserLayoutDir() : TEXT(""));
126 Вызывает checkf(LayoutsDirectory.Len() > 0, TEXT("LayoutsDirectory.Len() was 0 with LayoutType = %d"), int32(InLayoutsType))
128 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
129 Если (!PlatformFile.DirectoryExists(*LayoutsDirectory))
131   Вызывает PlatformFile.CreateDirectory(*LayoutsDirectory)
134 Возвращает LayoutsDirectory
```

<a id="sym-1056226"></a>

## FPrivateLayoutsMenu::GetIniFilesInFolderInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 137 · function

```
TArray<FString> FPrivateLayoutsMenu::GetIniFilesInFolderInternal(const FString & InStringDirectory)
```

AST · строки 137–144

```
140 Объявляет — TArray<FString> LayoutIniFileNames;
141 Объявляет — const FString LayoutIniFilePaths = FPaths::Combine(*InStringDirectory, TEXT("*.ini"));
142 Вызывает FFileManagerGeneric::Get().FindFiles(LayoutIniFileNames, *LayoutIniFilePaths, true, false)
143 Возвращает LayoutIniFileNames
```

<a id="sym-1056227"></a>

## FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 146 · function

```
bool FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal(const FString & InSourceFilePath,const FString & InTargetFilePath,const FText & InWhatIsThis,const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues,const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields,const bool bShowSaveToast)
```

AST · строки 146–332

```
150 Вызывает GConfig->UnloadFile(InSourceFilePath)
151 Вызывает GConfig->UnloadFile(InTargetFilePath)
153 Объявляет — bool bCleanLayoutNameAndDescriptionFields = false;
156 Если (bCleanLayoutNameAndDescriptionFieldsIfNoSameValues)
159   Объявляет — const FText LayoutNameSource = FLayoutSaveRestore::LoadSectionFromConfig(InSourceFilePath, "LayoutName");
160   Объявляет — const FText LayoutDescriptionSource = FLayoutSaveRestore::LoadSectionFromConfig(InSourceFilePath, "LayoutDescription");
163   Объявляет — const FText LayoutNameTarget = FLayoutSaveRestore::LoadSectionFromConfig(InTargetFilePath, "LayoutName");
164   Объявляет — const FText LayoutDescriptionTarget = FLayoutSaveRestore::LoadSectionFromConfig(InTargetFilePath, "LayoutDescription");
168   Если (!LayoutNameSource.IsEmpty() || !LayoutDescriptionSource.IsEmpty())
171     Если ((LayoutNameSource.ToString() != LayoutNameTarget.ToString()) || (LayoutDescriptionSource.ToString() != LayoutDescriptionTarget.ToString()))
173       Записывает в bCleanLayoutNameAndDescriptionFields значение true
175       Если (bShouldAskBeforeCleaningLayoutNameAndDescriptionFields)
178         Объявляет — const FText TextTitle = LOCTEXT("OverrideLayoutNameAndDescriptionFieldBodyTitle", "Preserve UI Layout Name and Description Fields?");
179         Объявляет — const FText TextBody = FText::Format( LOCTEXT("OverrideLayoutNameAndDescriptionFieldBody", "You are saving a layout that contains a custom layout name and/or description. Do you also want to copy these 2 properties?\n - Current layout name: {0}\n - Current layout description: {1}\n\nIf you select \"Preserve Values\", the displayed name and description of the original layout customization will also be copied into the new configuration file.\n\nIf you select \"Clear Values\", these fields will be emptied.\n\nIf you are not sure, select \"Preserve Values\" if you are exporting the layout configuration without making any changes, or \"Clear Values\" if you"" have made or plan to make changes to the layout.\n\n"), LayoutNameSource, LayoutDescriptionSource);
184         Объявляет — TSharedRef<SVerticalBox> DialogContents = SNew(SVerticalBox);
185         Операция — DialogContents->AddSlot() .Padding(0, 16, 0, 0) [ SNew(STextBlock) .Text(TextBody) ]
192         Объявляет — const FText PreserveValuesText = LOCTEXT("PreserveValuesText", "Preserve Values");
193         Объявляет — const FText ClearValuesText = LOCTEXT("ClearValuesText", "Clear Values");
194         Объявляет — const FText CancelText = NSLOCTEXT("Dialogs", "EAppReturnTypeCancel", "Cancel");
195         Объявляет — TSharedRef<SCustomDialog> CustomDialog = SNew(SCustomDialog) .Title(TextTitle) .Content() [ DialogContents ] .Buttons({ SCustomDialog::FButton(PreserveValuesText), SCustomDialog::FButton(ClearValuesText), SCustomDialog::FButton(CancelText) });
204         Объявляет — const int32 ButtonPressed = CustomDialog->ShowModal();
206         Если (ButtonPressed == 0)
208           Записывает в bCleanLayoutNameAndDescriptionFields значение false
211         Иначе
211           Если (ButtonPressed == 1)
213             Записывает в bCleanLayoutNameAndDescriptionFields значение true
216           Иначе
216             Если (ButtonPressed == 2 || ButtonPressed == -1)
218               Возвращает false
221             Иначе
223               Вызывает ensureMsgf(false, TEXT("This option should never occur, something went wrong!"))
224               Возвращает false
231 Объявляет — const FString TargetAbsoluteFilePath = FPaths::ConvertRelativePathToFull(InTargetFilePath);
232 Если (!FLayoutSaveRestore::DuplicateConfig(InSourceFilePath, InTargetFilePath))
234   Объявляет — const FText SourceAbsoluteFilePathText = FText::FromString(FPaths::ConvertRelativePathToFull(InSourceFilePath));
235   Объявляет — const FText TargetAbsoluteFilePathText = FText::FromString(TargetAbsoluteFilePath);
237   Объявляет — FMessageLog EditorErrors("EditorErrors");
238   Объявляет — FText TextBody;
239   Объявляет — FFormatNamedArguments Arguments;
240   Вызывает Arguments.Add(TEXT("WhatIs"), InWhatIsThis)
243   Если (!FPaths::FileExists(InSourceFilePath))
245     Вызывает Arguments.Add(TEXT("FileName"), SourceAbsoluteFilePathText)
246     Записывает в TextBody значение FText::Format(LOCTEXT("UnsuccessfulSave_NoExist_Notification", "The requested operation ({WhatIs}) was unsuccessful, the desired file does not exist. File path:\n{FileName}"), Arguments)
247     Вызывает EditorErrors.Warning(TextBody)
250   Иначе
250     Если (IFileManager::Get().IsReadOnly(*InTargetFilePath))
252       Вызывает Arguments.Add(TEXT("FileName"), TargetAbsoluteFilePathText)
253       Записывает в TextBody значение FText::Format(LOCTEXT("UnsuccessfulSave_ReadOnly_Notification", "The requested operation ({WhatIs}) was unsuccessful, the target file path is read-only. File path:\n{FileName}"), Arguments)
254       Вызывает EditorErrors.Warning(TextBody)
257     Иначе
257       Если (TargetAbsoluteFilePathText.EqualTo(SourceAbsoluteFilePathText))
259         Вызывает Arguments.Add(TEXT("SourceFileName"), SourceAbsoluteFilePathText)
260         Вызывает Arguments.Add(TEXT("FinalFileName"), TargetAbsoluteFilePathText)
261         Записывает в TextBody значение FText::Format(LOCTEXT("UnsuccessfulSave_Identical_Notification", "The requested operation ({WhatIs}) was unsuccessful, target and source layout file paths are the same ({SourceFileName})!\nAre you trying to import or replace a file that is already in the layouts folder? If so, remove the current file first."), Arguments)
262         Вызывает EditorErrors.Warning(TextBody)
265       Иначе
267         Вызывает Arguments.Add(TEXT("SourceFileName"), SourceAbsoluteFilePathText)
268         Вызывает Arguments.Add(TEXT("FinalFileName"), TargetAbsoluteFilePathText)
269         Записывает в TextBody значение FText::Format(LOCTEXT("UnsuccessfulSave_Fallback_Notification", "The requested operation ({WhatIs}) was unsuccessful while copying the layout file from\n{SourceFileName}\ninto\n{FinalFileName}\n\nUsually, this occurs when the introduced file name contains unsupported characters or the total path length exceeds the OS limit."), Arguments)
270         Вызывает EditorErrors.Warning(TextBody)
272   Вызывает EditorErrors.Notify(LOCTEXT("LoadUnsuccessful_Title", "Load Unsuccessful!"))
275   Вызывает FMessageDialog::Open(EAppMsgType::Ok, TextBody, LOCTEXT("UnsuccessfulCopyHeader", "Unsuccessful copy!"))
278   Возвращает false
281 Иначе
287   Если (bCleanLayoutNameAndDescriptionFields)
290     Вызывает FLayoutSaveRestore::SaveSectionToConfig(GEditorLayoutIni, "LayoutName", TEXT(""))
291     Вызывает FLayoutSaveRestore::SaveSectionToConfig(GEditorLayoutIni, "LayoutDescription", TEXT(""))
294     Объявляет — const bool bRead = true;
295     Вызывает GConfig->Flush(bRead, GEditorLayoutIni)
298     Если (TargetAbsoluteFilePath != FPaths::ConvertRelativePathToFull(GEditorLayoutIni))
300       Объявляет — const bool bShouldReplace = true;
301       Объявляет — const bool bCopyEvenIfReadOnly = true;
302       Объявляет — const bool bCopyAttributes = false;
303       Вызывает IFileManager::Get().Copy(*TargetAbsoluteFilePath, *GEditorLayoutIni, bShouldReplace, bCopyEvenIfReadOnly, bCopyAttributes)
308   Если (bShowSaveToast)
311     Объявляет — FNotificationInfo Info(FText::GetEmpty());
312     Записывает в Info.ExpireDuration значение 5.0f
313     Записывает в Info.bUseSuccessFailIcons значение false
314     Записывает в Info.bUseLargeFont значение false
316     Объявляет — TSharedPtr<SNotificationItem> SaveMessagePtr = FSlateNotificationManager::Get().AddNotification(Info);
317     Если (SaveMessagePtr.IsValid())
319       Объявляет — const FString HyperLinkString = TargetAbsoluteFilePath;
320       Объявляет — auto OpenScreenshotFolder = [HyperLinkString] { FPlatformProcess::ExploreFolder(*HyperLinkString); };
324       Вызывает SaveMessagePtr->SetText(LOCTEXT("SuccessfulSave_Toast", "Editor layout file saved as"))
325       Вызывает SaveMessagePtr->SetHyperlink(FSimpleDelegate::CreateLambda(OpenScreenshotFolder), FText::FromString(HyperLinkString))
326       Вызывает SaveMessagePtr->SetCompletionState(SNotificationItem::CS_Success)
331 Возвращает true
```

<a id="sym-1056228"></a>

## FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal::__anon9ed8cd320102

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 321 · function

```
FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal::__anon9ed8cd320102
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [HyperLinkString]
322 Вызывает FPlatformProcess::ExploreFolder(*HyperLinkString)
```

<a id="sym-1056229"></a>

## FPrivateLayoutsMenu::GetDisplayTextInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 334 · function

```
FText FPrivateLayoutsMenu::GetDisplayTextInternal(const FString & InString)
```

AST · строки 334–340

```
336 Объявляет — const FText DisplayNameText = FText::FromString(FPaths::GetBaseFilename(*InString));
337 Объявляет — const bool bIsBool = false;
338 Объявляет — const FText DisplayName = FText::FromString(FName::NameToDisplayString(DisplayNameText.ToString(), bIsBool));
339 Возвращает DisplayName
```

<a id="sym-1056230"></a>

## FPrivateLayoutsMenu::GetTooltipTextInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 342 · function

```
FText FPrivateLayoutsMenu::GetTooltipTextInternal(const FText & InDisplayName,const FString & InLayoutFilePath,const FText & InLayoutName)
```

AST · строки 342–354

```
344 Объявляет — FText Tooltip;
345 Если (InLayoutName.IsEmpty())
347   Записывает в Tooltip значение FText::Format(LOCTEXT("DisplayNameFmt", "Layout name:\n{0}\n\nFull file path:\n{1}"), InDisplayName, FText::FromString(InLayoutFilePath))
349 Иначе
351   Записывает в Tooltip значение FText::Format(LOCTEXT("LayoutNameFmt", "Description:\n{0}\n\nFull file path:\n{1}"), InLayoutName, FText::FromString(InLayoutFilePath))
353 Возвращает Tooltip
```

<a id="sym-1056231"></a>

## FPrivateLayoutsMenu::DisplayLayoutsInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 356 · function

```
void FPrivateLayoutsMenu::DisplayLayoutsInternal(FToolMenuSection & InSection,const TArray<FString> & InLayoutIniFileNames,const FString & InLayoutsDirectory,const ELayoutsMenu InLayoutsMenu,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 356–414

```
360 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < InLayoutIniFileNames.Num(); ++LayoutIndex)
362   Объявляет — FString LayoutFilePath = FConfigCacheIni::NormalizeConfigIniPath(*FPaths::Combine(InLayoutsDirectory, InLayoutIniFileNames[LayoutIndex]));
365   Вызывает GConfig->UnloadFile(LayoutFilePath)
366   Если (FLayoutSaveRestore::IsValidConfig(LayoutFilePath))
369     Объявляет — constexpr bool bAreSectionsOptional = true;
370     Объявляет — const FText LayoutName = FLayoutSaveRestore::LoadSectionFromConfig(LayoutFilePath, "LayoutName", bAreSectionsOptional);
371     Объявляет — const FText LayoutDescription = FLayoutSaveRestore::LoadSectionFromConfig(LayoutFilePath, "LayoutDescription", bAreSectionsOptional);
373     Объявляет — const FText DisplayName = (!LayoutName.IsEmpty() ? LayoutName : GetDisplayTextInternal(InLayoutIniFileNames[LayoutIndex]));
374     Объявляет — const FText Tooltip = GetTooltipTextInternal(DisplayName, LayoutFilePath, LayoutDescription);
377     Объявляет — FUIAction UIAction;
378     Если (InLayoutsMenu == ELayoutsMenu::Load)
380       Записывает в UIAction значение FUIAction(FExecuteAction::CreateStatic(&FLayoutsMenuLoad::LoadLayout, LayoutIndex, InLayoutsType))
382     Иначе
382       Если (InLayoutsMenu == ELayoutsMenu::Save)
384         Если (FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal(InLayoutsType))
386           Записывает в UIAction значение FUIAction(FExecuteAction::CreateStatic(&FLayoutsMenuSave::OverrideLayout, LayoutIndex, InLayoutsType))
388         Иначе
391           Переходит к следующей итерации — continue;
394       Иначе
394         Если (InLayoutsMenu == ELayoutsMenu::Remove)
396           Если (FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal(InLayoutsType))
398             Записывает в UIAction значение FUIAction(FExecuteAction::CreateStatic(&FLayoutsMenuRemove::RemoveLayout, LayoutIndex, InLayoutsType))
400           Иначе
403             Переходит к следующей итерации — continue;
406         Иначе
408           Вызывает ensureMsgf(false, TEXT("InLayoutsMenu = %d."), int32(InLayoutsMenu))
411     Вызывает InSection.AddMenuEntry(NAME_None, DisplayName, Tooltip, FSlateIcon(), FToolUIActionChoice(UIAction))
```

<a id="sym-1056232"></a>

## FPrivateLayoutsMenu::GetOriginalEditorLayoutIniFilePathInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 416 · function

```
const FString & FPrivateLayoutsMenu::GetOriginalEditorLayoutIniFilePathInternal()
```

Границы Ctags · строки 416–420

```
418 Объявляет — static const FString OriginalEditorLayoutIniFilePath = GEditorLayoutIni + TEXT("_orig.ini");
419 Возвращает OriginalEditorLayoutIniFilePath
```

<a id="sym-1056233"></a>

## FPrivateLayoutsMenu::GetDuplicatedEditorLayoutIniFilePathInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 422 · function

```
const FString & FPrivateLayoutsMenu::GetDuplicatedEditorLayoutIniFilePathInternal()
```

Границы Ctags · строки 422–426

```
424 Объявляет — static const FString DuplicatedEditorLayoutIniFilePath = GEditorLayoutIni + TEXT("_temp.ini");
425 Возвращает DuplicatedEditorLayoutIniFilePath
```

<a id="sym-1056234"></a>

## FPrivateLayoutsMenu::AreFilesIdenticalInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 428 · function

```
bool FPrivateLayoutsMenu::AreFilesIdenticalInternal(const FString & InFirstFileFullPath,const FString & InSecondFileFullPath)
```

AST · строки 428–450

```
433 Объявляет — const bool bHaveSameSize = (IFileManager::Get().FileSize(*InFirstFileFullPath) == IFileManager::Get().FileSize(*InSecondFileFullPath));
435 Если (bHaveSameSize)
438   Объявляет — FString StringFirstFileFullPath;
439   Вызывает FFileHelper::LoadFileToString(StringFirstFileFullPath, *InFirstFileFullPath)
440   Объявляет — FString StringSecondFileFullPath;
441   Вызывает FFileHelper::LoadFileToString(StringSecondFileFullPath, *InSecondFileFullPath)
443   Возвращает (StringFirstFileFullPath == StringSecondFileFullPath)
446 Иначе
448   Возвращает false
```

<a id="sym-1056235"></a>

## FPrivateLayoutsMenu::RemoveTempEditorLayoutIniFilesInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 452 · function

```
void FPrivateLayoutsMenu::RemoveTempEditorLayoutIniFilesInternal()
```

AST · строки 452–465

```
454 Объявляет — const bool bRequireExists = false;
455 Объявляет — const bool bEvenIfReadOnly = true;
456 Объявляет — const bool bIsQuiet = false;
458 Объявляет — const FString& DuplicatedEditorLayoutIniFilePath = GetDuplicatedEditorLayoutIniFilePathInternal();
459 Вызывает IFileManager::Get().Delete(*DuplicatedEditorLayoutIniFilePath, bRequireExists, bEvenIfReadOnly, bIsQuiet)
460 Вызывает GConfig->UnloadFile(DuplicatedEditorLayoutIniFilePath)
462 Объявляет — const FString& OriginalEditorLayoutIniFilePath = GetOriginalEditorLayoutIniFilePathInternal();
463 Вызывает IFileManager::Get().Delete(*OriginalEditorLayoutIniFilePath, bRequireExists, bEvenIfReadOnly, bIsQuiet)
464 Вызывает GConfig->UnloadFile(OriginalEditorLayoutIniFilePath)
```

<a id="sym-1056236"></a>

## FPrivateLayoutsMenu::IsLayoutCheckedInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 467 · function

```
bool FPrivateLayoutsMenu::IsLayoutCheckedInternal(const FString & InLayoutFullPath,const bool bCheckTempFileToo)
```

AST · строки 467–495

```
470 Если (AreFilesIdenticalInternal(InLayoutFullPath, GEditorLayoutIni))
472   Возвращает true
475 Иначе
475   Если (bCheckTempFileToo)
477     Объявляет — const FString& OriginalEditorLayoutIniFilePath = GetOriginalEditorLayoutIniFilePathInternal();
478     Объявляет — const FString& DuplicatedEditorLayoutIniFilePath = GetDuplicatedEditorLayoutIniFilePathInternal();
479     Если (AreFilesIdenticalInternal(GEditorLayoutIni, DuplicatedEditorLayoutIniFilePath))
481       Возвращает AreFilesIdenticalInternal(InLayoutFullPath, OriginalEditorLayoutIniFilePath)
484     Иначе
486       Вызывает RemoveTempEditorLayoutIniFilesInternal()
487       Возвращает false
491   Иначе
493     Возвращает false
```

<a id="sym-1056237"></a>

## FPrivateLayoutsMenu::GetProjectLayoutSectionName

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 497 · function

```
FText FPrivateLayoutsMenu::GetProjectLayoutSectionName()
```

AST · строки 497–502

```
499 Объявляет — const FString ProjectDir = FPaths::ProjectDir();
500 Объявляет — const FString ProjectDirName = FPaths::GetBaseFilename(FPaths::GetPath(ProjectDir));
501 Возвращает FText::Format(LOCTEXT("ProjectLayoutsHeader", "{0} Layouts"), FText::FromString(ProjectDirName))
```

<a id="sym-1056238"></a>

## FPrivateLayoutsMenu::MakeXLayoutsMenuInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 504 · function

```
void FPrivateLayoutsMenu::MakeXLayoutsMenuInternal(UToolMenu * InToolMenu,const ELayoutsMenu InLayoutsMenu)
```

AST · строки 504–523

```
507 Объявляет — const TArray<FLayoutsMenu::ELayoutsType> LayoutSectionTypes = InLayoutsMenu == ELayoutsMenu::Load ? TArray<FLayoutsMenu::ELayoutsType>({FLayoutsMenu::ELayoutsType::Engine, FLayoutsMenu::ELayoutsType::Project, FLayoutsMenu::ELayoutsType::User}) : /*InLayoutsMenu == ELayoutsMenu::Save|Remove ? */ TArray<FLayoutsMenu::ELayoutsType>({FLayoutsMenu::ELayoutsType::User});
510 Перебор — for (const FLayoutsMenu::ELayoutsType LayoutSectionType : LayoutSectionTypes)
512   Объявляет — FToolMenuSection& Section = ( LayoutSectionType == FLayoutsMenu::ELayoutsType::Engine ? InToolMenu->AddSection("DefaultLayouts", LOCTEXT("DefaultLayoutsHeading", "Default Layouts")) : LayoutSectionType == FLayoutsMenu::ELayoutsType::Project ? InToolMenu->AddSection("ProjectDefaultLayouts", GetProjectLayoutSectionName()) : /*LayoutSectionType == FLayoutsMenu::ELayoutsType::User ?*/ InToolMenu->AddSection("UserDefaultLayouts", LOCTEXT("UserDefaultLayoutsHeading", "User Layouts")));
517   Объявляет — const FString LayoutsDirectory = CreateAndGetDefaultLayoutDirInternal(LayoutSectionType);
519   Объявляет — const TArray<FString> LayoutIniFileNames = GetIniFilesInFolderInternal(LayoutsDirectory);
521   Вызывает DisplayLayoutsInternal(Section, LayoutIniFileNames, LayoutsDirectory, InLayoutsMenu, LayoutSectionType)
```

<a id="sym-1056239"></a>

## FPrivateLayoutsMenu::CanChooseLayoutWhenReadInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 525 · function

```
bool FPrivateLayoutsMenu::CanChooseLayoutWhenReadInternal()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 525–529

```
528 Возвращает true
```

<a id="sym-1056240"></a>

## FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 531 · function

```
bool FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal(const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 531–535

```
534 Возвращает (InLayoutsType == FLayoutsMenu::ELayoutsType::User)
```

<a id="sym-1056241"></a>

## FPrivateLayoutsMenu::SaveLayoutWithoutRemovingTempLayoutFiles

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 537 · function

```
void FPrivateLayoutsMenu::SaveLayoutWithoutRemovingTempLayoutFiles()
```

AST · строки 537–545

```
540 Вызывает FGlobalTabmanager::Get()->SaveAllVisualState()
543 Объявляет — const bool bRead = true;
544 Вызывает GConfig->Flush(bRead, GEditorLayoutIni)
```

<a id="sym-1056242"></a>

## FPrivateLayoutsMenu::CheckAskUserToClosePIESIE

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 547 · function

```
bool FPrivateLayoutsMenu::CheckAskUserToClosePIESIE(const FText & InitialMessage)
```

AST · строки 547–583

```
549 Если (!GEditor)
551   Вызывает ensureMsgf(false, TEXT("GEditor should not be false when CheckAskUserToClosePIESIE() is called."))
552   Возвращает true
555 Объявляет — const bool bIsPIEOrSIERunning = ((GEditor && GEditor->PlayWorld) || GIsPlayInEditorWorld);
556 Если (!bIsPIEOrSIERunning)
558   Возвращает true
562 Объявляет — const FText TextTitle = LOCTEXT("CheckAskUserToClosePIESIEIfYesHeaderPIE", "Close PIE/SIE?");
563 Объявляет — const FText IfYesText = LOCTEXT("CheckAskUserToClosePIESIEIfYesBodyPIE", "If \"Yes\", your current game instances (PIE or SIE) will be closed. Any unsaved changes in those will also be lost.");
564 Объявляет — const FText IfNoText = LOCTEXT("CheckAskUserToClosePIESIEIfNoBody", "If \"No\", you can manually reload the layout from the \"User Layouts\" section later.");
565 Объявляет — const FText TextBody = FText::Format(LOCTEXT("ClosePIESIEAssetEditorsBody", "{0}\n\n{1}\n\n{2}"), InitialMessage, IfYesText, IfNoText);
567 Если (EAppReturnType::Yes != FMessageDialog::Open(EAppMsgType::YesNo, TextBody, TextTitle))
569   Возвращает false
572 Если (GEditor && GEditor->PlayWorld)
574   Вызывает GEditor->EndPlayMap()
576 Иначе
578   Вызывает ensureMsgf(false, TEXT("This has not been tested because the code does not reach this by default. The layout is loaded through the Editor UI, and GIsPlayInEditorWorld should" " not have any kind of Editor UI, so it should not be possible to load a layout in that status."))
582 Возвращает true
```

<a id="sym-1056243"></a>

## FPrivateLayoutsMenu::SaveExportLayoutCommon

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 585 · function

```
void FPrivateLayoutsMenu::SaveExportLayoutCommon(const FString & InDefaultDirectory,const bool bMustBeSavedInDefaultDirectory,const FText & InWhatIsThis,const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields)
```

AST · строки 585–684

```
589 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
590 Если (DesktopPlatform)
592   Объявляет — bool bWereFilesSelected = false;
593   Объявляет — TArray<FString> LayoutFilePaths;
594   Объявляет — bool bWasDialogOpened = bMustBeSavedInDefaultDirectory;
596   Если (bMustBeSavedInDefaultDirectory)
598     Объявляет — TArray<FName> LayoutNames;
599     Вызывает LayoutNames.Emplace(FLayoutSaveRestore::LoadSectionFromConfig(GEditorLayoutIni, "LayoutName").ToString())
600     Объявляет — TArray<FName> LayoutDescriptions;
601     Вызывает LayoutDescriptions.Emplace(FLayoutSaveRestore::LoadSectionFromConfig(GEditorLayoutIni, "LayoutDescription").ToString())
604     Объявляет — const FText NewLayoutName = LOCTEXT("NewLayoutName", "My New Layout");
605     Записывает в LayoutNames[0] значение FName(NewLayoutName.ToString())
607     Объявляет — const FText NewLayoutDescription = LOCTEXT("NewLayoutDescription", "Tooltip for My New Layout");
608     Записывает в LayoutDescriptions[0] значение FName(NewLayoutDescription.ToString())
611     Объявляет — const TSharedRef<FSaveLayoutDialogParams> SaveLayoutDialogParams = MakeShared<FSaveLayoutDialogParams>(InDefaultDirectory, TEXT(".ini"), LayoutNames, LayoutDescriptions);
612     Записывает в bWasDialogOpened значение FSaveLayoutDialogUtils::CreateSaveLayoutAsDialogInStandaloneWindow(SaveLayoutDialogParams)
613     Записывает в bWereFilesSelected значение SaveLayoutDialogParams->bWereFilesSelected
614     Записывает в LayoutFilePaths значение SaveLayoutDialogParams->LayoutFilePaths
615     Записывает в LayoutNames значение SaveLayoutDialogParams->LayoutNames
616     Записывает в LayoutDescriptions значение SaveLayoutDialogParams->LayoutDescriptions
619     Если (bWereFilesSelected && LayoutNames.Num() > 0 && LayoutDescriptions.Num() > 0 && (LayoutNames[0].ToString().Len() > 0 || LayoutDescriptions[0].ToString().Len() > 0))
621       Вызывает checkf(LayoutNames.Num() == LayoutDescriptions.Num(), TEXT("There should be the same number of LayoutNames and LayoutDescriptions."))
622       Цикл — for (int32 Index = 0; Index < LayoutNames.Num(); ++Index)
624         Объявляет — const FString LayoutName = LayoutNames[Index].ToString();
625         Объявляет — const FString LayoutDescription = LayoutDescriptions[Index].ToString();
627         Вызывает FLayoutSaveRestore::SaveSectionToConfig(GEditorLayoutIni, "LayoutName", LayoutName)
628         Вызывает FLayoutSaveRestore::SaveSectionToConfig(GEditorLayoutIni, "LayoutDescription", LayoutDescription)
630         Объявляет — const bool bRead = true;
631         Вызывает GConfig->Flush(bRead, GEditorLayoutIni)
636   Если (!bWasDialogOpened)
639     Объявляет — const FString DefaultFile = "";
640     Записывает в bWereFilesSelected значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), TEXT("Export a Layout Configuration File"), InDefaultDirectory, DefaultFile, TEXT("Layout configuration files|*.ini|"), EFileDialogFlags::None, //EFileDialogFlags::Multiple, // Allow/Avoid multiple file selection LayoutFilePaths )
651   Если (bWereFilesSelected && LayoutFilePaths.Num() > 0)
654     Объявляет — FString FirstGoodLayoutFile = "";
655     Перебор — for (const FString& LayoutFilePath : LayoutFilePaths)
658       Объявляет — const FString LayoutFilePathAbsolute = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::GetPath(LayoutFilePath));
659       Объявляет — const FString DefaultDirectoryAbsolute = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::GetPath(InDefaultDirectory));
660       Если (!bMustBeSavedInDefaultDirectory || (LayoutFilePathAbsolute == DefaultDirectoryAbsolute))
663         Объявляет — const FString& SourceFilePath = GEditorLayoutIni;
664         Объявляет — const FString& TargetFilePath = LayoutFilePath;
665         Объявляет — const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues = !bMustBeSavedInDefaultDirectory;
666         Объявляет — const bool bShowSaveToast = true;
667         Вызывает TrySaveLayoutOrWarnInternal(SourceFilePath, TargetFilePath, InWhatIsThis, bCleanLayoutNameAndDescriptionFieldsIfNoSameValues, bShouldAskBeforeCleaningLayoutNameAndDescriptionFields, bShowSaveToast)
671       Иначе
674         Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("SaveAsFailedMsg", "In order to save the layout and allow Unreal to use it, you must save it in the predefined folder:\n{0}\n\nNevertheless, you tried to save it in:\n{1}\n\nIf you simply wish to export a copy of the current configuration in {1} (e.g., to later copy it into a different machine), you could use the \"Export Layout...\" functionality. However, Unreal would not be able to load it until you import it with \"Import Layout...\"."), FText::FromString(DefaultDirectoryAbsolute), FText::FromString(LayoutFilePathAbsolute)), LOCTEXT("SaveAsFailedMsg_Title", "Save As Failed"))
```

<a id="sym-1056244"></a>

## FPrivateLayoutsMenu::GetNumberLayoutFiles

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 686 · function

```
int32 FPrivateLayoutsMenu::GetNumberLayoutFiles(const FString & InLayoutsDirectory)
```

AST · строки 686–703

```
689 Объявляет — const TArray<FString> LayoutIniFileNames = GetIniFilesInFolderInternal(InLayoutsDirectory);
691 Объявляет — int32 NumberLayoutFiles = 0;
692 Перебор — for (const FString& LayoutIniFileName : LayoutIniFileNames)
694   Объявляет — const FString LayoutFilePath = FPaths::Combine(InLayoutsDirectory, LayoutIniFileName);
695   Вызывает GConfig->UnloadFile(LayoutFilePath)
696   Если (FLayoutSaveRestore::IsValidConfig(LayoutFilePath))
698     Операция — ++NumberLayoutFiles
702 Возвращает NumberLayoutFiles
```

<a id="sym-1056245"></a>

## FLayoutsMenuLoad::MakeLoadLayoutsMenu

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 710 · function

```
void FLayoutsMenuLoad::MakeLoadLayoutsMenu(UToolMenu * InToolMenu)
```

AST · строки 710–731

```
713 Вызывает FPrivateLayoutsMenu::MakeXLayoutsMenuInternal(InToolMenu, FPrivateLayoutsMenu::ELayoutsMenu::Load)
716 Если (GetDefault<UEditorStyleSettings>()->bEnableUserEditorLayoutManagement)
718   Объявляет — FToolMenuSection& Section = InToolMenu->FindOrAddSection("UserDefaultLayouts");
721   Если (FLayoutsMenu::IsThereUserLayouts())
723     Вызывает Section.AddSeparator("AdditionalSectionsSeparator")
728   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().ImportLayout)
```

<a id="sym-1056246"></a>

## FLayoutsMenuLoad::CanLoadChooseLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 733 · function

```
bool FLayoutsMenuLoad::CanLoadChooseLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 733–736

```
735 Возвращает !FLayoutsMenu::IsLayoutChecked(InLayoutIndex, InLayoutsType) && FPrivateLayoutsMenu::CanChooseLayoutWhenReadInternal()
```

<a id="sym-1056247"></a>

## FLayoutsMenuLoad::ReloadCurrentLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 738 · function

```
void FLayoutsMenuLoad::ReloadCurrentLayout()
```

AST · строки 738–798

```
741 Если (!FPrivateLayoutsMenu::CheckAskUserToClosePIESIE(LOCTEXT("AreYouSureToLoadHeader", "Are you sure you want to continue loading the selected layout profile?")))
743   Завершает вызов без значения
754 Объявляет — const bool bShouldReplace = true;
755 Объявляет — const bool bEvenIfReadOnly = true;
756 Объявляет — const bool bCopyAttributes = false;
757 Объявляет — const FString& OriginalEditorLayoutIniFilePath = FPrivateLayoutsMenu::GetOriginalEditorLayoutIniFilePathInternal();
758 Вызывает IFileManager::Get().Copy(*OriginalEditorLayoutIniFilePath, *GEditorLayoutIni, bShouldReplace, bEvenIfReadOnly, bCopyAttributes)
759 Вызывает GConfig->UnloadFile(OriginalEditorLayoutIniFilePath)
761 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = (GEditor ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>() : nullptr);
762 Объявляет — const bool bAreAssetEditorOpened = (AssetEditorSubsystem ? AssetEditorSubsystem->GetAllEditedAssets().Num() > 0 : false);
763 Объявляет — TOptional<bool> bAutoRestoreAndDisableSavingOverride;
764 Если (bAreAssetEditorOpened)
767   Вызывает AssetEditorSubsystem->SaveOpenAssetEditors(true)
768   Записывает в bAutoRestoreAndDisableSavingOverride значение AssetEditorSubsystem->GetAutoRestoreAndDisableSavingOverride()
769   Вызывает AssetEditorSubsystem->SetAutoRestoreAndDisableSavingOverride(true)
771 Вызывает FGlobalTabmanager::Get()->SetCanSavePersistentLayouts(false)
773 Вызывает EditorReinit()
775 Вызывает FGlobalTabmanager::Get()->SetCanSavePersistentLayouts(true)
776 Если (bAreAssetEditorOpened)
778   Вызывает check(AssetEditorSubsystem)
780   Вызывает AssetEditorSubsystem->RestorePreviouslyOpenAssets()
781   Вызывает AssetEditorSubsystem->SetAutoRestoreAndDisableSavingOverride(bAutoRestoreAndDisableSavingOverride)
784 Вызывает FPrivateLayoutsMenu::SaveLayoutWithoutRemovingTempLayoutFiles()
786 Объявляет — const bool bCheckTempFileToo = false;
787 Если (FPrivateLayoutsMenu::IsLayoutCheckedInternal(OriginalEditorLayoutIniFilePath, bCheckTempFileToo))
789   Вызывает FPrivateLayoutsMenu::RemoveTempEditorLayoutIniFilesInternal()
792 Иначе
794   Объявляет — const FString& DuplicatedEditorLayoutIniFilePath = FPrivateLayoutsMenu::GetDuplicatedEditorLayoutIniFilePathInternal();
795   Вызывает IFileManager::Get().Copy(*DuplicatedEditorLayoutIniFilePath, *GEditorLayoutIni, bShouldReplace, bEvenIfReadOnly, bCopyAttributes)
796   Вызывает GConfig->UnloadFile(DuplicatedEditorLayoutIniFilePath)
```

<a id="sym-1056248"></a>

## FLayoutsMenuLoad::LoadLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 800 · function

```
void FLayoutsMenuLoad::LoadLayout(const FString & InLayoutPath,bool bInSkipLayoutReload)
```

AST · строки 800–814

```
803 Объявляет — const FString& SourceFilePath = InLayoutPath;
804 Объявляет — const FString& TargetFilePath = GEditorLayoutIni;
805 Объявляет — const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues = false;
806 Объявляет — const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields = false;
807 Объявляет — const bool SucessfullySaved = FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal(SourceFilePath, TargetFilePath, LOCTEXT("LoadLayoutText", "loading the layout"), bCleanLayoutNameAndDescriptionFieldsIfNoSameValues, bShouldAskBeforeCleaningLayoutNameAndDescriptionFields);
810 Если (SucessfullySaved && !bInSkipLayoutReload)
812   Вызывает FLayoutsMenuLoad::ReloadCurrentLayout()
```

<a id="sym-1056249"></a>

## FLayoutsMenuLoad::LoadLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 816 · function

```
void FLayoutsMenuLoad::LoadLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 816–820

```
819 Вызывает LoadLayout(FLayoutsMenu::GetLayout(InLayoutIndex, InLayoutsType))
```

<a id="sym-1056250"></a>

## FLayoutsMenuLoad::ImportLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 822 · function

```
void FLayoutsMenuLoad::ImportLayout()
```

AST · строки 822–900

```
825 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
826 Если (DesktopPlatform)
829   Объявляет — TArray<FString> LayoutFilePaths;
830   Объявляет — const FString LastDirectory = FPaths::ProjectContentDir();
831   Объявляет — const FString DefaultDirectory = LastDirectory;
832   Объявляет — const FString DefaultFile = "";
833   Объявляет — const bool bWereFilesSelected = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), TEXT("Import a Layout Configuration File"), DefaultDirectory, DefaultFile, TEXT("Layout configuration files|*.ini|"), EFileDialogFlags::Multiple, //EFileDialogFlags::None, // Allow/Avoid multiple file selection LayoutFilePaths );
843   Если (bWereFilesSelected && LayoutFilePaths.Num() > 0)
846     Объявляет — const FString UserLayoutsDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(FLayoutsMenu::ELayoutsType::User);
848     Объявляет — FString FirstGoodLayoutFile = "";
849     Объявляет — const FText TrySaveLayoutOrWarnInternalText = LOCTEXT("ImportLayoutText", "importing the layout");
850     Перебор — for (const FString& LayoutFilePath : LayoutFilePaths)
853       Вызывает GConfig->UnloadFile(LayoutFilePath)
854       Если (FLayoutSaveRestore::IsValidConfig(LayoutFilePath))
856         Если (FirstGoodLayoutFile == "")
858           Записывает в FirstGoodLayoutFile значение LayoutFilePath
861         Объявляет — const FString& SourceFilePath = LayoutFilePath;
862         Объявляет — const FString& TargetFilePath = FPaths::Combine(FPaths::GetPath(UserLayoutsDirectory), FPaths::GetCleanFilename(LayoutFilePath));
863         Объявляет — const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues = false;
864         Объявляет — const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields = false;
865         Вызывает FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal(SourceFilePath, TargetFilePath, TrySaveLayoutOrWarnInternalText, bCleanLayoutNameAndDescriptionFieldsIfNoSameValues, bShouldAskBeforeCleaningLayoutNameAndDescriptionFields)
869       Иначе
871         Объявляет — FFormatNamedArguments Arguments;
872         Вызывает Arguments.Add(TEXT("FileName"), FText::FromString(FPaths::ConvertRelativePathToFull(LayoutFilePath)))
873         Объявляет — const FText TextBody = FText::Format(LOCTEXT("UnsuccessfulImportBody", "Unsuccessful import, {FileName} is not a layout configuration file!"), Arguments);
874         Объявляет — const FText TextTitle = LOCTEXT("UnsuccessfulImportHeader", "Unsuccessful Import!");
875         Вызывает FMessageDialog::Open(EAppMsgType::Ok, TextBody, TextTitle)
879     Если (!FPrivateLayoutsMenu::CheckAskUserToClosePIESIE(LOCTEXT("LayoutImportClosePIEAndEditorAssetsHeader", "The layout(s) were successfully imported into the \"User Layouts\" section. Do you want to continue loading the selected layout profile?")))
881       Завершает вызов без значения
884     Если (FirstGoodLayoutFile != "")
886       Объявляет — const FString& SourceFilePath = FirstGoodLayoutFile;
887       Объявляет — const FString& TargetFilePath = GEditorLayoutIni;
888       Объявляет — const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues = false;
889       Объявляет — const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields = false;
890       Объявляет — const bool SucessfullySaved = FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal(SourceFilePath, TargetFilePath, TrySaveLayoutOrWarnInternalText, bCleanLayoutNameAndDescriptionFieldsIfNoSameValues, bShouldAskBeforeCleaningLayoutNameAndDescriptionFields);
893       Если (SucessfullySaved)
895         Вызывает ReloadCurrentLayout()
```

<a id="sym-1056251"></a>

## FLayoutsMenuSave::MakeSaveLayoutsMenu

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 907 · function

```
void FLayoutsMenuSave::MakeSaveLayoutsMenu(UToolMenu * InToolMenu)
```

AST · строки 907–935

```
909 Если (GetDefault<UEditorStyleSettings>()->bEnableUserEditorLayoutManagement)
912   Вызывает FPrivateLayoutsMenu::MakeXLayoutsMenuInternal(InToolMenu, FPrivateLayoutsMenu::ELayoutsMenu::Save)
916   Объявляет — FToolMenuSection& Section = InToolMenu->FindOrAddSection("UserDefaultLayouts");
919   Если (FLayoutsMenu::IsThereUserLayouts())
921     Вызывает Section.AddSeparator("AdditionalSectionsSeparator")
926   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().SaveLayoutAs)
931   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().ExportLayout)
```

<a id="sym-1056252"></a>

## FLayoutsMenuSave::CanSaveChooseLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 937 · function

```
bool FLayoutsMenuSave::CanSaveChooseLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 937–940

```
939 Возвращает !FLayoutsMenu::IsLayoutChecked(InLayoutIndex, InLayoutsType) && FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal(InLayoutsType)
```

<a id="sym-1056253"></a>

## FLayoutsMenuSave::OverrideLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 942 · function

```
void FLayoutsMenuSave::OverrideLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 942–975

```
945 Вызывает checkf(InLayoutsType == FLayoutsMenu::ELayoutsType::User, TEXT("Default layouts should never be modified, so this function should never be called."))
948 Объявляет — const FString LayoutsDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(InLayoutsType);
950 Объявляет — const TArray<FString> LayoutIniFileNames = FPrivateLayoutsMenu::GetIniFilesInFolderInternal(LayoutsDirectory);
951 Объявляет — const FString DesiredLayoutFullPath = FPaths::Combine(FPaths::GetPath(LayoutsDirectory), LayoutIniFileNames[InLayoutIndex]);
953 Если (!FSaveLayoutDialogUtils::OverrideLayoutDialog(LayoutIniFileNames[InLayoutIndex]))
955   Завершает вызов без значения
961 Объявляет — constexpr bool bSkipReload = true;
962 Вызывает FLayoutsMenuLoad::LoadLayout(DesiredLayoutFullPath, bSkipReload)
965 Объявляет — const FString& SourceFilePath = GEditorLayoutIni;
966 Объявляет — const FString& TargetFilePath = DesiredLayoutFullPath;
968 Вызывает SaveLayout()
970 Объявляет — const bool bCleanLayoutNameAndDescriptionFieldsIfNoSameValues = true;
971 Объявляет — const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields = false;
972 Объявляет — const bool bShowSaveToast = true;
973 Вызывает FPrivateLayoutsMenu::TrySaveLayoutOrWarnInternal(SourceFilePath, TargetFilePath, LOCTEXT("OverrideLayoutText", "overriding the layout"), bCleanLayoutNameAndDescriptionFieldsIfNoSameValues, bShouldAskBeforeCleaningLayoutNameAndDescriptionFields, bShowSaveToast)
```

<a id="sym-1056254"></a>

## FLayoutsMenuSave::SaveLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 977 · function

```
void FLayoutsMenuSave::SaveLayout()
```

AST · строки 977–988

```
980 Вызывает FPrivateLayoutsMenu::SaveLayoutWithoutRemovingTempLayoutFiles()
982 Объявляет — const bool bCheckTempFileToo = false;
983 Объявляет — const FString& DuplicatedEditorLayoutIniFilePath = FPrivateLayoutsMenu::GetDuplicatedEditorLayoutIniFilePathInternal();
984 Если (!FPrivateLayoutsMenu::IsLayoutCheckedInternal(DuplicatedEditorLayoutIniFilePath, bCheckTempFileToo))
986   Вызывает FPrivateLayoutsMenu::RemoveTempEditorLayoutIniFilesInternal()
```

<a id="sym-1056255"></a>

## FLayoutsMenuSave::SaveLayoutAs

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 990 · function

```
void FLayoutsMenuSave::SaveLayoutAs()
```

AST · строки 990–1000

```
993 Вызывает SaveLayout()
995 Объявляет — const FString DefaultDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(FLayoutsMenu::ELayoutsType::User);
996 Объявляет — const bool bMustBeSavedInDefaultDirectory = true;
997 Объявляет — const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields = false;
998 Вызывает FPrivateLayoutsMenu::SaveExportLayoutCommon(DefaultDirectory, bMustBeSavedInDefaultDirectory, LOCTEXT("SaveLayoutText", "saving the layout"), bShouldAskBeforeCleaningLayoutNameAndDescriptionFields)
```

<a id="sym-1056256"></a>

## FLayoutsMenuSave::ExportLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1002 · function

```
void FLayoutsMenuSave::ExportLayout()
```

AST · строки 1002–1012

```
1005 Вызывает SaveLayout()
1007 Объявляет — const FString DefaultDirectory = FPaths::ProjectContentDir();
1008 Объявляет — const bool bMustBeSavedInDefaultDirectory = false;
1009 Объявляет — const bool bShouldAskBeforeCleaningLayoutNameAndDescriptionFields = true;
1010 Вызывает FPrivateLayoutsMenu::SaveExportLayoutCommon(DefaultDirectory, bMustBeSavedInDefaultDirectory, LOCTEXT("ExportLayoutText", "exporting the layout"), bShouldAskBeforeCleaningLayoutNameAndDescriptionFields)
```

<a id="sym-1056257"></a>

## FLayoutsMenuRemove::MakeRemoveLayoutsMenu

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1019 · function

```
void FLayoutsMenuRemove::MakeRemoveLayoutsMenu(UToolMenu * InToolMenu)
```

AST · строки 1019–1040

```
1021 Если (GetDefault<UEditorStyleSettings>()->bEnableUserEditorLayoutManagement)
1024   Вызывает FPrivateLayoutsMenu::MakeXLayoutsMenuInternal(InToolMenu, FPrivateLayoutsMenu::ELayoutsMenu::Remove)
1028   Объявляет — FToolMenuSection& Section = InToolMenu->FindOrAddSection("UserDefaultLayouts");
1031   Если (FLayoutsMenu::IsThereUserLayouts())
1033     Вызывает Section.AddSeparator("AdditionalSectionsSeparator")
1037   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().RemoveUserLayouts)
```

<a id="sym-1056258"></a>

## FLayoutsMenuRemove::CanRemoveChooseLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1042 · function

```
bool FLayoutsMenuRemove::CanRemoveChooseLayout(const FLayoutsMenu::ELayoutsType InLayoutsType)
```

Возвращает результат FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal с аргументами InLayoutsType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1045

```
1044 Возвращает FPrivateLayoutsMenu::CanChooseLayoutWhenWriteInternal(InLayoutsType)
```

<a id="sym-1056259"></a>

## GetLayoutJsonFileName

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1047 · function

```
FString GetLayoutJsonFileName(const FString & InConfigFileName)
```

AST · строки 1047–1056

```
1049 Объявляет — const FString JsonFileName = FPaths::GetBaseFilename(InConfigFileName) + TEXT(".json");
1050 Ветка препроцессора — #ifdef UE_SAVED_DIR_OVERRIDE
1051   Объявляет — const FString UserSettingsPath = FPaths::Combine(FPlatformProcess::UserSettingsDir(), TEXT(UE_STRINGIZE(UE_SAVED_DIR_OVERRIDE)), TEXT("Editor"), JsonFileName);
1052   Ветка препроцессора — #else
1053     Объявляет — const FString UserSettingsPath = FPaths::Combine(FPlatformProcess::UserSettingsDir(), FApp::GetEpicProductIdentifier(), TEXT("Editor"), JsonFileName);
1055 Возвращает UserSettingsPath
```

<a id="sym-1056260"></a>

## FLayoutsMenuRemove::RemoveLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1058 · function

```
void FLayoutsMenuRemove::RemoveLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

AST · строки 1058–1085

```
1061 Вызывает checkf(InLayoutsType == FLayoutsMenu::ELayoutsType::User, TEXT("Default layouts should never be modified, so this function should never be called."))
1064 Объявляет — const FString LayoutsDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(InLayoutsType);
1066 Объявляет — const TArray<FString> LayoutIniFileNames = FPrivateLayoutsMenu::GetIniFilesInFolderInternal(LayoutsDirectory);
1067 Объявляет — const FString DesiredLayoutFullPath = FPaths::Combine(FPaths::GetPath(LayoutsDirectory), LayoutIniFileNames[InLayoutIndex]);
1069 Объявляет — const FText TextFileNameToRemove = FText::FromString(FPaths::GetBaseFilename(LayoutIniFileNames[InLayoutIndex]));
1070 Объявляет — const FText TextBody = FText::Format(LOCTEXT("ActionRemoveMsg", "Are you sure you want to permanently delete the layout profile \"{0}\"? This action cannot be undone."), TextFileNameToRemove);
1071 Объявляет — const FText TextTitle = FText::Format(LOCTEXT("RemoveUILayout_Title", "Remove UI Layout \"{0}\"?"), TextFileNameToRemove);
1072 Если (EAppReturnType::Ok != FMessageDialog::Open(EAppMsgType::OkCancel, TextBody, TextTitle))
1074   Завершает вызов без значения
1077 Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*DesiredLayoutFullPath)
1080 Объявляет — const FString TargetJsonFilepath = GetLayoutJsonFileName(LayoutIniFileNames[InLayoutIndex]);
1081 Если (FLayoutSaveRestore::IsValidConfig(TargetJsonFilepath))
1083   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*TargetJsonFilepath)
```

<a id="sym-1056261"></a>

## FLayoutsMenuRemove::RemoveUserLayouts

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1087 · function

```
void FLayoutsMenuRemove::RemoveUserLayouts()
```

AST · строки 1087–1132

```
1090 Объявляет — const FString UserLayoutsDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(FLayoutsMenu::ELayoutsType::User);
1092 Объявляет — const int32 NumberUserLayoutFiles = FPrivateLayoutsMenu::GetNumberLayoutFiles(UserLayoutsDirectory);
1094 Если (NumberUserLayoutFiles > 0)
1097   Объявляет — const FText TextBody = FText::Format(LOCTEXT("ActionRemoveAllUserLayoutMsg", "Are you sure you want to permanently remove {0} layout {0}|plural(one=profile,other=profiles)? This action cannot be undone."), NumberUserLayoutFiles);
1098   Объявляет — const FText TextTitle = LOCTEXT("RemoveAllUserLayouts_Title", "Remove All User-Created Layouts?");
1099   Если (EAppReturnType::Ok != FMessageDialog::Open(EAppMsgType::OkCancel, TextBody, TextTitle))
1101     Завершает вызов без значения
1104   Объявляет — const TArray<FString> UserLayoutIniFileNames = FPrivateLayoutsMenu::GetIniFilesInFolderInternal(UserLayoutsDirectory);
1106   Перебор — for (const FString& UserLayoutIniFileName : UserLayoutIniFileNames)
1109     Объявляет — const FString LayoutFilePath = FPaths::Combine(UserLayoutsDirectory, UserLayoutIniFileName);
1110     Вызывает GConfig->UnloadFile(LayoutFilePath)
1111     Если (FLayoutSaveRestore::IsValidConfig(LayoutFilePath))
1113       Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*LayoutFilePath)
1117     Объявляет — const FString TargetJsonFilepath = GetLayoutJsonFileName(UserLayoutIniFileName);
1118     Если (FLayoutSaveRestore::IsValidConfig(TargetJsonFilepath))
1120       Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*TargetJsonFilepath)
1125 Иначе
1128   Объявляет — const FText TextBody = LOCTEXT("UnsuccessfulRemoveLayoutBody", "There are no layout profile files created by the user, so none could be removed.");
1129   Объявляет — const FText TextTitle = LOCTEXT("UnsuccessfulRemoveLayoutHeader", "Unsuccessful Remove All User Layouts!");
1130   Вызывает FMessageDialog::Open(EAppMsgType::Ok, TextBody, TextTitle)
```

<a id="sym-1056262"></a>

## FLayoutsMenu::GetLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1139 · function

```
FString FLayoutsMenu::GetLayout(const int32 InLayoutIndex,const ELayoutsType InLayoutsType)
```

AST · строки 1139–1147

```
1142 Объявляет — const FString LayoutsDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(InLayoutsType);
1143 Объявляет — const TArray<FString> LayoutIniFileNames = FPrivateLayoutsMenu::GetIniFilesInFolderInternal(LayoutsDirectory);
1144 Объявляет — const FString DesiredLayoutFullPath = FPaths::Combine(FPaths::GetPath(LayoutsDirectory), LayoutIniFileNames[InLayoutIndex]);
1146 Возвращает DesiredLayoutFullPath
```

<a id="sym-1056263"></a>

## FLayoutsMenu::IsThereUserLayouts

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1149 · function

```
bool FLayoutsMenu::IsThereUserLayouts()
```

AST · строки 1149–1155

```
1152 Объявляет — const FString UserLayoutsDirectory = FPrivateLayoutsMenu::CreateAndGetDefaultLayoutDirInternal(ELayoutsType::User);
1154 Возвращает FPrivateLayoutsMenu::GetNumberLayoutFiles(UserLayoutsDirectory) > 0
```

<a id="sym-1056264"></a>

## FLayoutsMenu::IsLayoutChecked

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.cpp, строка 1157 · function

```
bool FLayoutsMenu::IsLayoutChecked(const int32 InLayoutIndex,const ELayoutsType InLayoutsType)
```

AST · строки 1157–1166

```
1159 Ветка препроцессора — #if PLATFORM_MAC // On Mac, each time a key is pressed, all menus are re-generated, stalling the Editor given that SaveLayout is slow on Mac because it does not caches as in Windows.
1160   Возвращает false
1161   Ветка препроцессора — #else
1163     Объявляет — const bool bCheckTempFileToo = true;
1164     Возвращает FPrivateLayoutsMenu::IsLayoutCheckedInternal(GetLayout(InLayoutIndex, InLayoutsType), bCheckTempFileToo)
```

<a id="sym-1056265"></a>

## FLayoutsMenu::GetLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 31 · prototype

```
FString FLayoutsMenu::GetLayout(const int32 InLayoutIndex,const ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056262)

Комментарий исходника

```
Static
Get the full (engine, project, or user) layout file path.
Helper function for LoadLayoutI, SaveLayoutI, and RemoveLayoutI.
@param InLayoutIndex Index associated with the desired layout profile ini file to be read/written.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
```

<a id="sym-1056266"></a>

## FLayoutsMenu::IsThereUserLayouts

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 38 · prototype

```
bool FLayoutsMenu::IsThereUserLayouts()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056263)

Комментарий исходника

```
Static
Checks whether there are user-created layouts.
@return true if there is at least a layout in the user layouts directory.
```

<a id="sym-1056267"></a>

## FLayoutsMenu::IsLayoutChecked

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 47 · prototype

```
bool FLayoutsMenu::IsLayoutChecked(const int32 InLayoutIndex,const ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056264)

Комментарий исходника

```
Static
Checks which (engine, project, or user) layout entry should be checked.
@param InLayoutIndex Index from the selected layout.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
@return true if the menu entry should be checked.
```

<a id="sym-1056268"></a>

## FLayoutsMenuLoad::MakeLoadLayoutsMenu

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 60 · prototype

```
void FLayoutsMenuLoad::MakeLoadLayoutsMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056245)

Комментарий исходника

```
Static
It creates the layout load selection menu.
```

<a id="sym-1056269"></a>

## FLayoutsMenuLoad::CanLoadChooseLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 69 · prototype

```
bool FLayoutsMenuLoad::CanLoadChooseLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056246)

Комментарий исходника

```
Static
Checks if the load menu can choose the selected (engine, project, or user) layout to load it.
@param InLayoutIndex Index from the selected layout.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
@return true if the selected layout can be read.
```

<a id="sym-1056270"></a>

## FLayoutsMenuLoad::ReloadCurrentLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 76 · prototype

```
void FLayoutsMenuLoad::ReloadCurrentLayout()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056247)

Комментарий исходника

```
Static
It re-loads the current Editor UI Layout (from GEditorLayoutIni).
This function is used for many of the functions of FLayoutsMenuLoad.
```

<a id="sym-1056271"></a>

## FLayoutsMenuLoad::LoadLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 84 · prototype

```
void FLayoutsMenuLoad::LoadLayout(const FString & InLayoutPath,bool bInSkipLayoutReload=false)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056248)

Комментарий исходника

```
Static
Load the visual layout state of the editor from an existing layout profile ini file, given its file path.
@param InLayoutPath File path associated with the desired layout profile ini file to be read/written.
@param bInSkipLayoutReload Prevents FLayoutsMenuLoad::ReloadCurrentLayout() from being called after loading the specified layout profile.
```

<a id="sym-1056272"></a>

## FLayoutsMenuLoad::LoadLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 92 · prototype

```
void FLayoutsMenuLoad::LoadLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056249)

Комментарий исходника

```
Static
Load the visual layout state of the editor from an existing (engine, project, or user-based) layout profile ini file.
@param InLayoutIndex Index associated with the desired layout profile ini file to be read/written.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
```

<a id="sym-1056273"></a>

## FLayoutsMenuLoad::ImportLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 99 · prototype

```
void FLayoutsMenuLoad::ImportLayout()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056250)

Комментарий исходника

```
Static
Import a visual layout state of the editor from a custom directory path and with a custom file name chosen by the user.
It saves it into the user layout folder, and loads it.
```

<a id="sym-1056274"></a>

## FLayoutsMenuSave::MakeSaveLayoutsMenu

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 112 · prototype

```
void FLayoutsMenuSave::MakeSaveLayoutsMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056251)

Комментарий исходника

```
Static
It creates the layout save selection menu.
```

<a id="sym-1056275"></a>

## FLayoutsMenuSave::CanSaveChooseLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 121 · prototype

```
bool FLayoutsMenuSave::CanSaveChooseLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056252)

Комментарий исходника

```
Static
Checks if the save menu can choose the selected (engine, project, or user-based) layout to modify it.
@param InLayoutIndex Index from the selected layout.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
@return true if the selected layout can be modified/removed.
```

<a id="sym-1056276"></a>

## FLayoutsMenuSave::OverrideLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 129 · prototype

```
void FLayoutsMenuSave::OverrideLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056253)

Комментарий исходника

```
Static
Override the visual layout state of the editor in an existing (engine, project, or user-based) layout profile ini file.
@param InLayoutIndex Index associated with the desired layout profile ini file to be read/written.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
```

<a id="sym-1056277"></a>

## FLayoutsMenuSave::SaveLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 137 · prototype

```
void FLayoutsMenuSave::SaveLayout()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056254)

Комментарий исходника

```
Static
Save the visual layout state of the editor (if changes to the layout have been made since the last time it was saved).
If no changes has been made to the layout, the file is not updated (given that it would not be required).
Any function that saves the layout (e.g., OverrideLayoutI, OverrideUserLayoutI, SaveLayoutAs, ExportLayout, etc.) should internally call this function.
```

<a id="sym-1056278"></a>

## FLayoutsMenuSave::SaveLayoutAs

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 143 · prototype

```
void FLayoutsMenuSave::SaveLayoutAs()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056255)

Комментарий исходника

```
Static
Save the visual layout state of the editor with a custom file name chosen by the user.
```

<a id="sym-1056279"></a>

## FLayoutsMenuSave::ExportLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 149 · prototype

```
void FLayoutsMenuSave::ExportLayout()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056256)

Комментарий исходника

```
Static
Export the visual layout state of the editor in a custom directory path and with a custom file name chosen by the user.
```

<a id="sym-1056280"></a>

## FLayoutsMenuRemove::MakeRemoveLayoutsMenu

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 162 · prototype

```
void FLayoutsMenuRemove::MakeRemoveLayoutsMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056257)

Комментарий исходника

```
Static
It creates the layout remove selection menu.
```

<a id="sym-1056281"></a>

## FLayoutsMenuRemove::CanRemoveChooseLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 170 · prototype

```
bool FLayoutsMenuRemove::CanRemoveChooseLayout(const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056258)

Комментарий исходника

```
Static
Checks if the remove menu can choose the selected (engine, project, or user-based) layout to remove it.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
@return true if the selected layout can be modified/removed.
```

<a id="sym-1056282"></a>

## FLayoutsMenuRemove::RemoveLayout

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 178 · prototype

```
void FLayoutsMenuRemove::RemoveLayout(const int32 InLayoutIndex,const FLayoutsMenu::ELayoutsType InLayoutsType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056260)

Комментарий исходника

```
Static
Remove an existing (engine, project, or user-based) layout profile ini file.
@param InLayoutIndex Index associated with the desired layout profile ini file to be read/written.
@param InLayoutsType ELayoutsType associated with the desired type of layout (engine, project, or user-based).
```

<a id="sym-1056283"></a>

## FLayoutsMenuRemove::RemoveUserLayouts

Source/Editor/MainFrame/Private/Menus/LayoutsMenu.h, строка 184 · prototype

```
void FLayoutsMenuRemove::RemoveUserLayouts()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056261)

Комментарий исходника

```
Static
Remove all the layout customizations created by the user.
```

<a id="sym-1056284"></a>

## UE::MainMenu::Private::MakeSpawnerToolMenuEntry

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 43 · function

```
void UE::MainMenu::Private::MakeSpawnerToolMenuEntry(TSharedPtr<FTabManager> TabManager,FToolMenuSection & InSection,const TSharedPtr<FTabSpawnerEntry> & InSpawner)
```

AST · строки 43–56

```
45 Если (!InSpawner->IsHidden())
47   Вызывает InSection.AddMenuEntry( NAME_None, InSpawner->GetDisplayName().IsEmpty() ? FText::FromName(InSpawner->GetTabType()) : InSpawner->GetDisplayName(), InSpawner->GetTooltipText(), InSpawner->GetIcon(), TabManager->GetUIActionForTabSpawnerMenuEntry(InSpawner), EUserInterfaceActionType::Check )
```

<a id="sym-1056285"></a>

## UE::MainMenu::Private::PopulateTabSpawnerToolMenu_Helper

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 58 · function

```
void UE::MainMenu::Private::PopulateTabSpawnerToolMenu_Helper(UToolMenu * InMenu,TSharedPtr<FTabManager> TabManager,TSharedRef<FWorkspaceItem> InMenuStructure,TSharedRef<TArray<TWeakPtr<FTabSpawnerEntry>>> AllSpawners,const int32 RecursionLevel,bool PutLabelOnSection)
```

AST · строки 58–102

```
60 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(InMenuStructure->GetFName());
61 Если (PutLabelOnSection)
63   Записывает в Section.Label значение InMenuStructure->GetDisplayName()
66 Перебор — for (const TSharedRef<FWorkspaceItem>& Child : InMenuStructure->GetChildItems())
69   Объявляет — const TSharedPtr<FTabSpawnerEntry> Spawner = Child->AsSpawnerEntry();
70   Если (Spawner.IsValid())
73     Если (AllSpawners->Contains(Spawner.ToSharedRef()))
75       Вызывает MakeSpawnerToolMenuEntry(TabManager, Section, Spawner)
78   Иначе
78     Если (Child->HasChildrenIn(*AllSpawners))
81       Если (RecursionLevel % 2 == 0)
84         Вызывает PopulateTabSpawnerToolMenu_Helper(InMenu, TabManager, Child, AllSpawners, RecursionLevel+1, true)
86       Иначе
89         Объявляет — FToolMenuEntry& SubMenu = Section.AddSubMenu( Child->GetFName(), Child->GetDisplayName(), Child->GetTooltipText(), FNewToolMenuDelegate::CreateStatic(&PopulateTabSpawnerToolMenu_Helper, TabManager, Child, AllSpawners, RecursionLevel+1, false), FToolUIActionChoice(), EUserInterfaceActionType::Button, false, Child->GetIcon() );
```

<a id="sym-1056286"></a>

## UE::MainMenu::Private::PopulateTabSpawnerToolMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 104 · function

```
void UE::MainMenu::Private::PopulateTabSpawnerToolMenu(const TSharedPtr<FTabManager> & TabManager,UToolMenu * InMenu,TSharedRef<FWorkspaceItem> MenuStructure,bool bIncludeOrphanedMenus)
```

AST · строки 104–130

```
106 Объявляет — TSharedRef< TArray< TWeakPtr<FTabSpawnerEntry> > > AllSpawners = MakeShared< TArray< TWeakPtr<FTabSpawnerEntry> > >(TabManager->CollectSpawners());
108 Если (bIncludeOrphanedMenus)
110   Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
113   Перебор — for (const TWeakPtr<FTabSpawnerEntry>& WeakSpawner : *AllSpawners)
115     Объявляет — const TSharedPtr<FTabSpawnerEntry> Spawner = WeakSpawner.Pin();
116     Если (!Spawner)
118       Переходит к следующей итерации — continue;
121     Объявляет — const bool bHasNoPlaceInMenuStructure = !Spawner->GetParent().IsValid();
122     Если ( bHasNoPlaceInMenuStructure )
124       Вызывает MakeSpawnerToolMenuEntry(TabManager, UnnamedSection, Spawner)
129 Вызывает PopulateTabSpawnerToolMenu_Helper(InMenu, TabManager, MenuStructure, AllSpawners, 0, false)
```

<a id="sym-1056287"></a>

## UE::MainMenu::Private::PopulateTabSpawnerToolSection

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 132 · function

```
void UE::MainMenu::Private::PopulateTabSpawnerToolSection(TSharedPtr<FTabManager> TabManager,FToolMenuSection & InSection,const FName & TabType)
```

AST · строки 132–143

```
134 Объявляет — TSharedPtr<FTabSpawnerEntry> Spawner = TabManager->FindTabSpawnerFor(TabType);
135 Если (Spawner.IsValid())
137   Вызывает MakeSpawnerToolMenuEntry(TabManager, InSection, Spawner)
139 Иначе
141   Вызывает UE_LOGF(LogMainFrame, Warning, "PopulateTabSpawnerMenu failed to find entry for %ls", *(TabType.ToString()))
```

<a id="sym-1056288"></a>

## FMainMenu::RegisterFileMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 147 · function

```
void FMainMenu::RegisterFileMenu()
```

AST · строки 147–174

```
149 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
150 Объявляет — UToolMenu* FileMenu = ToolMenus->RegisterMenu("MainFrame.MainMenu.File");
152 Вызывает FileMenu->AddSection("FileOpen", LOCTEXT("FileOpenHeading", "Open"), FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
154 Объявляет — FToolMenuSection& FileAssetSection = FileMenu->FindOrAddSection("FileAsset");
154 Операция — ;
156 Записывает в FileAssetSection.InsertPosition значение FToolMenuInsert("FileOpen", EToolMenuInsertType::After)
158 Вызывает FileAssetSection.AddMenuEntry(FGlobalEditorCommonCommands::Get().SummonOpenAssetDialog)
162 Объявляет — FToolMenuSection& FileSaveSection = FileMenu->AddSection("FileSave", LOCTEXT("FileSaveHeading", "Save"), FToolMenuInsert("FileAsset", EToolMenuInsertType::After));
166 Вызывает FileSaveSection.AddMenuEntry(FMainFrameCommands::Get().SaveAll)
169 Вызывает FileSaveSection.AddMenuEntry(FMainFrameCommands::Get().ChooseFilesToSave)
172 Вызывает RegisterFileProjectMenu()
173 Вызывает RegisterExitMenuItems()
```

<a id="sym-1056289"></a>

## FMainMenu::RegisterEditMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 181 · function

```
void FMainMenu::RegisterEditMenu()
```

AST · строки 181–262

```
183 Объявляет — UToolMenu* EditMenu = UToolMenus::Get()->RegisterMenu("MainFrame.MainMenu.Edit");
185 Объявляет — FToolMenuSection& Section = EditMenu->AddSection("EditHistory", LOCTEXT("HistoryHeading", "History"));
186 Операция — struct Local { /** @return Returns a dynamic text string for Undo that contains the name of the action */ static FText GetUndoLabelText() { return FText::Format(LOCTEXT("DynamicUndoLabel", "Undo {0}"), GUnrealEd->Trans->GetUndoContext().Title); } /** @return Returns a dynamic text string for Redo that contains the name of the action */ static FText GetRedoLabelText() { return FText::Format(LOCTEXT("DynamicRedoLabel", "Redo {0}"), GUnrealEd->Trans->GetRedoContext().Title); } }
202 Объявляет — TAttribute<FText> DynamicUndoLabel;
203 Вызывает DynamicUndoLabel.BindStatic(&Local::GetUndoLabelText)
204 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Undo, DynamicUndoLabel)
207 Объявляет — TAttribute< FText > DynamicRedoLabel;
208 Вызывает DynamicRedoLabel.BindStatic( &Local::GetRedoLabelText )
209 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Redo, DynamicRedoLabel)
212 Вызывает Section.AddMenuEntry( "UndoHistory", LOCTEXT("UndoHistoryTabTitle", "Undo History"), LOCTEXT("UndoHistoryTooltipText", "View the entire undo history."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "UndoHistory.TabIcon"), FUIAction(FExecuteAction::CreateLambda([](){ IUndoHistoryEditorModule::Get().ExecuteOpenUndoHistory(); } )) )
220 Вызывает IUndoHistoryEditorModule::Get()
224 Объявляет — FToolMenuSection& Section = EditMenu->AddSection("Configuration", LOCTEXT("ConfigurationHeading", "Configuration"));
225 Если (GetDefault<UEditorStyleSettings>()->bExpandConfigurationMenus)
227   Вызывает Section.AddSubMenu( "EditorPreferencesSubMenu", LOCTEXT("EditorPreferencesSubMenuLabel", "Editor Preferences"), LOCTEXT("EditorPreferencesSubMenuToolTip", "Configure the behavior and features of this Editor"), FNewToolMenuDelegate::CreateStatic(&FSettingsMenu::MakeMenu, FName("Editor")), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon") )
236   Вызывает Section.AddSubMenu( "ProjectSettingsSubMenu", LOCTEXT("ProjectSettingsSubMenuLabel", "Project Settings"), LOCTEXT("ProjectSettingsSubMenuToolTip", "Change the settings of the currently loaded project"), FNewToolMenuDelegate::CreateStatic(&FSettingsMenu::MakeMenu, FName("Project")), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon") )
245 Иначе
247   Объявляет — const FGlobalEditorCommonCommands& GlobalEditorCommands = FGlobalEditorCommonCommands::Get();
248   Вызывает Section.AddMenuEntry(GlobalEditorCommands.OpenEditorPreferences)
249   Вызывает Section.AddMenuEntry(GlobalEditorCommands.OpenKeyboardShortcuts)
250   Вызывает Section.AddMenuEntry(GlobalEditorCommands.OpenProjectSettings)
253 Вызывает Section.AddDynamicEntry("PluginsEditor", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { //@todo The tab system needs to be able to be extendable by plugins [9/3/2013 Justin.Sargent] if (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor)) { UE::MainMenu::Private::PopulateTabSpawnerToolSection(FGlobalTabmanager::Get().ToSharedPtr(), InSection, FName(TEXT("PluginsEditor"))); } }))
```

<a id="sym-1056290"></a>

## FMainMenu::RegisterEditMenu::Local::GetUndoLabelText

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 189 · function

```
FText FMainMenu::RegisterEditMenu::Local::GetUndoLabelText()
```

AST · строки 189–192

```
191 Возвращает FText::Format(LOCTEXT("DynamicUndoLabel", "Undo {0}"), GUnrealEd->Trans->GetUndoContext().Title)
```

<a id="sym-1056291"></a>

## FMainMenu::RegisterEditMenu::Local::GetRedoLabelText

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 195 · function

```
FText FMainMenu::RegisterEditMenu::Local::GetRedoLabelText()
```

AST · строки 195–198

```
197 Возвращает FText::Format(LOCTEXT("DynamicRedoLabel", "Redo {0}"), GUnrealEd->Trans->GetRedoContext().Title)
```

<a id="sym-1056292"></a>

## FMainMenu::RegisterEditMenu::__anona695c8660102

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 217 · function

```
FMainMenu::RegisterEditMenu::__anona695c8660102()
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — []
217 Вызывает IUndoHistoryEditorModule::Get().ExecuteOpenUndoHistory()
```

<a id="sym-1056293"></a>

## FMainMenu::RegisterEditMenu::__anona695c8660202

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 254 · function

```
FMainMenu::RegisterEditMenu::__anona695c8660202(FToolMenuSection& InSection)
```

Лямбда AST · строки 254–260

```
253 Захват лямбды — []
256 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
258   Вызывает UE::MainMenu::Private::PopulateTabSpawnerToolSection(FGlobalTabmanager::Get().ToSharedPtr(), InSection, FName(TEXT("PluginsEditor")))
```

<a id="sym-1056294"></a>

## FMainMenu::RegisterWindowMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 268 · function

```
void FMainMenu::RegisterWindowMenu()
```

AST · строки 268–357

```
270 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("MainFrame.MainMenu.Window");
274 Вызывает Menu->AddDynamicSection("TabManagerSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (USlateTabManagerContext* TabManagerContext = InMenu->FindContext<USlateTabManagerContext>()) { if (TSharedPtr<FTabManager> TabManager = TabManagerContext->TabManager.Pin()) { // The global tab manager will be the tab manager for nomad tabs that appear docked as major tabs. However major tabs are not spawned // via the window menu so ignore anything from the global tab manager since it is responsible for major tabs only if(TabManager != FGlobalTabmanager::Get()) { // Local editor tabs { constexpr bool bDisplayOrphanedTabs = false; UE::MainMenu::Private::PopulateTabSpawnerToolMenu(TabManager, InMenu, TabManager->GetLocalWorkspaceMenuRoot(), bDisplayOrphanedTabs); } // General tabs { constexpr bool bDisplayOrphanedTabs = true; const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure(); UE::MainMenu::Private::PopulateTabSpawnerToolMenu(TabManager, InMenu, MenuStructure.GetStructureRoot(), bDisplayOrphanedTabs); } } } } }))
302 Вызывает Menu->AddSection("GetContent", NSLOCTEXT("MainAppMenu", "GetContentHeader", "Get Content"))
306 Объявляет — FToolMenuSection& Section = Menu->AddSection("WindowLayout", NSLOCTEXT("MainAppMenu", "LayoutManagementHeader", "Layout"));
308 Вызывает Section.AddEntry(FToolMenuEntry::InitSubMenu( "LoadLayout", NSLOCTEXT("LayoutMenu", "LayoutLoadHeader", "Load Layout"), NSLOCTEXT("LayoutMenu", "LoadLayoutsSubMenu_ToolTip", "Load a layout configuration from disk"), FNewToolMenuDelegate::CreateStatic(&FLayoutsMenuLoad::MakeLoadLayoutsMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.LoadLayout") ))
319 Вызывает Section.AddDynamicEntry("OverrideAndRemoveLayout", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (GetDefault<UEditorStyleSettings>()->bEnableUserEditorLayoutManagement) { // Save Layout InSection.AddEntry(FToolMenuEntry::InitSubMenu( "OverrideLayout", NSLOCTEXT("LayoutMenu", "OverrideLayoutsSubMenu", "Save Layout"), NSLOCTEXT("LayoutMenu", "OverrideLayoutsSubMenu_ToolTip", "Save your current layout configuration on disk"), FNewToolMenuDelegate::CreateStatic(&FLayoutsMenuSave::MakeSaveLayoutsMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveLayout") )); // Remove Layout InSection.AddEntry(FToolMenuEntry::InitSubMenu( "RemoveLayout", NSLOCTEXT("LayoutMenu", "RemoveLayoutsSubMenu", "Remove Layout"), NSLOCTEXT("LayoutMenu", "RemoveLayoutsSubMenu_ToolTip", "Remove a layout configuration from disk"), FNewToolMenuDelegate::CreateStatic(&FLayoutsMenuRemove::MakeRemoveLayoutsMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.RemoveLayout") )); } }))
345 Ветка препроцессора — #if !PLATFORM_MAC && !PLATFORM_LINUX // On Mac/Linux windowed fullscreen mode in the editor is currently unavailable
347   Объявляет — const FName FullscreenSeparatorName = "FullscreenSeparator";
349   Вызывает Section.AddSeparator(FullscreenSeparatorName)
352   Объявляет — FToolMenuEntry& FullscreenEntry = Section.AddMenuEntry(FMainFrameCommands::Get().ToggleFullscreen);
353   Записывает в FullscreenEntry.InsertPosition.Position значение EToolMenuInsertType::After
354   Записывает в FullscreenEntry.InsertPosition.Name значение FullscreenSeparatorName
```

<a id="sym-1056295"></a>

## FMainMenu::RegisterWindowMenu::__anona695c8660302

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 275 · function

```
FMainMenu::RegisterWindowMenu::__anona695c8660302(UToolMenu* InMenu)
```

Лямбда AST · строки 275–299

```
274 Захват лямбды — []
276 Если (USlateTabManagerContext* TabManagerContext = InMenu->FindContext<USlateTabManagerContext>())
278   Если (TSharedPtr<FTabManager> TabManager = TabManagerContext->TabManager.Pin())
282     Если (TabManager != FGlobalTabmanager::Get())
286       Объявляет — constexpr bool bDisplayOrphanedTabs = false;
287       Вызывает UE::MainMenu::Private::PopulateTabSpawnerToolMenu(TabManager, InMenu, TabManager->GetLocalWorkspaceMenuRoot(), bDisplayOrphanedTabs)
292       Объявляет — constexpr bool bDisplayOrphanedTabs = true;
293       Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
294       Вызывает UE::MainMenu::Private::PopulateTabSpawnerToolMenu(TabManager, InMenu, MenuStructure.GetStructureRoot(), bDisplayOrphanedTabs)
```

<a id="sym-1056296"></a>

## FMainMenu::RegisterWindowMenu::__anona695c8660402

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 320 · function

```
FMainMenu::RegisterWindowMenu::__anona695c8660402(FToolMenuSection& InSection)
```

Лямбда AST · строки 320–342

```
319 Захват лямбды — []
321 Если (GetDefault<UEditorStyleSettings>()->bEnableUserEditorLayoutManagement)
324   Вызывает InSection.AddEntry(FToolMenuEntry::InitSubMenu( "OverrideLayout", NSLOCTEXT("LayoutMenu", "OverrideLayoutsSubMenu", "Save Layout"), NSLOCTEXT("LayoutMenu", "OverrideLayoutsSubMenu_ToolTip", "Save your current layout configuration on disk"), FNewToolMenuDelegate::CreateStatic(&FLayoutsMenuSave::MakeSaveLayoutsMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveLayout") ))
333   Вызывает InSection.AddEntry(FToolMenuEntry::InitSubMenu( "RemoveLayout", NSLOCTEXT("LayoutMenu", "RemoveLayoutsSubMenu", "Remove Layout"), NSLOCTEXT("LayoutMenu", "RemoveLayoutsSubMenu_ToolTip", "Remove a layout configuration from disk"), FNewToolMenuDelegate::CreateStatic(&FLayoutsMenuRemove::MakeRemoveLayoutsMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.RemoveLayout") ))
```

<a id="sym-1056297"></a>

## FMainMenu::RegisterHelpMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 364 · function

```
void FMainMenu::RegisterHelpMenu()
```

AST · строки 364–402

```
366 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("MainFrame.MainMenu.Help");
368 Объявляет — FToolMenuSection& ReferenceSection = Menu->AddSection("Reference", NSLOCTEXT("MainHelpMenu", "ReferenceSection", "Reference"));
370 Вызывает ReferenceSection.AddMenuEntry(FMainFrameCommands::Get().DocumentationHome)
371 Вызывает ReferenceSection.AddMenuEntry(FMainFrameCommands::Get().BrowseAPIReference)
372 Вызывает ReferenceSection.AddMenuEntry(FMainFrameCommands::Get().BrowseCVars)
375 Объявляет — FToolMenuSection& CommunitySection = Menu->AddSection("Community", NSLOCTEXT("MainHelpMenu", "CommunitySection", "Community"));
377 Вызывает CommunitySection.AddMenuEntry(FMainFrameCommands::Get().VisitCommunityHome)
378 Вызывает CommunitySection.AddMenuEntry(FMainFrameCommands::Get().VisitOnlineLearning)
379 Вызывает CommunitySection.AddMenuEntry(FMainFrameCommands::Get().VisitForums)
380 Вызывает CommunitySection.AddMenuEntry(FMainFrameCommands::Get().VisitSearchForAnswersPage)
381 Вызывает CommunitySection.AddMenuEntry(FMainFrameCommands::Get().VisitCommunitySnippets)
384 Объявляет — FToolMenuSection& BugReportingSection = Menu->AddSection("Support", NSLOCTEXT("MainHelpMenu", "SupportSection", "Support"));
386 Вызывает BugReportingSection.AddMenuEntry(FMainFrameCommands::Get().VisitSupportWebSite)
387 Вызывает BugReportingSection.AddMenuEntry(FMainFrameCommands::Get().ReportABug)
388 Вызывает BugReportingSection.AddMenuEntry(FMainFrameCommands::Get().OpenIssueTracker)
391 Объявляет — FToolMenuSection& HelpApplicationSection = Menu->AddSection("HelpApplication", NSLOCTEXT("MainHelpMenu", "Application", "Application"));
394 Ветка препроцессора — #if !PLATFORM_MAC // Handled by app's menu in menu bar
395   Вызывает HelpApplicationSection.AddMenuEntry(FMainFrameCommands::Get().AboutUnrealEd)
398 Вызывает HelpApplicationSection.AddMenuEntry(FMainFrameCommands::Get().CreditsUnrealEd)
399 Вызывает HelpApplicationSection.AddSeparator("EpicGamesHelp")
400 Вызывает HelpApplicationSection.AddMenuEntry(FMainFrameCommands::Get().VisitEpicGamesDotCom)
```

<a id="sym-1056298"></a>

## FMainMenu::MakeMainMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 406 · function

```
TSharedRef<SWidget> FMainMenu::MakeMainMenu(const TSharedPtr<FTabManager> & TabManager,const FName MenuName,FToolMenuContext & ToolMenuContext)
```

AST · строки 406–431

```
409 Вызывает FMainFrameActionCallbacks::CacheProjectNames()
411 Вызывает RegisterMainMenu()
413 Вызывает RegisterNomadMainMenu()
415 Вызывает ToolMenuContext.AppendCommandList(FMainFrameCommands::ActionList)
417 Объявляет — USlateTabManagerContext* ContextObject = NewObject<USlateTabManagerContext>();
418 Записывает в ContextObject->TabManager значение TabManager
419 Вызывает ToolMenuContext.AddObject(ContextObject)
422 Объявляет — TSharedRef<SWidget> MenuBarWidget = UToolMenus::Get()->GenerateWidget(MenuName, ToolMenuContext);
423 Если (MenuBarWidget != SNullWidget::NullWidget)
426   Объявляет — TSharedRef<SMultiBoxWidget> MultiBoxWidget = StaticCastSharedRef<SMultiBoxWidget>(MenuBarWidget);
427   Вызывает TabManager->SetMenuMultiBox(ConstCastSharedRef<FMultiBox>(MultiBoxWidget->GetMultiBox()), MultiBoxWidget)
430 Возвращает MenuBarWidget
```

<a id="sym-1056299"></a>

## FMainMenu::RegisterMainMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 433 · function

```
void FMainMenu::RegisterMainMenu()
```

AST · строки 433–496

```
435 Операция — #define LOCTEXT_NAMESPACE "MainMenu"
437 Объявляет — static const FName MainMenuName("MainFrame.MainMenu");
438 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
439 Если (ToolMenus->IsMenuRegistered(MainMenuName))
441   Завершает вызов без значения
444 Вызывает RegisterFileMenu()
445 Вызывает RegisterEditMenu()
446 Вызывает RegisterWindowMenu()
447 Вызывает RegisterToolsMenu()
448 Вызывает RegisterHelpMenu()
450 Объявляет — UToolMenu* MenuBar = ToolMenus->RegisterMenu(MainMenuName, NAME_None, EMultiBoxType::MenuBar);
452 Объявляет — static const FName MainMenuStyleName("WindowMenuBar");
454 Записывает в MenuBar->StyleName значение MainMenuStyleName
456 Вызывает MenuBar->AddSubMenu( "MainMenu", NAME_None, "File", LOCTEXT("FileMenu", "File"), LOCTEXT("FileMenu_ToolTip", "Open the file menu") )
464 Вызывает MenuBar->AddSubMenu( "MainMenu", NAME_None, "Edit", LOCTEXT("EditMenu", "Edit"), LOCTEXT("EditMenu_ToolTip", "Open the edit menu") )
472 Вызывает MenuBar->AddSubMenu( "MainMenu", NAME_None, "Window", LOCTEXT("WindowMenu", "Window"), LOCTEXT("WindowMenu_ToolTip", "Open new windows or tabs.") )
480 Вызывает MenuBar->AddSubMenu( "MainMenu", NAME_None, "Tools", LOCTEXT("ToolsMenu", "Tools"), LOCTEXT("ToolsMenu_ToolTip", "Level Tools") )
489 Вызывает MenuBar->AddSubMenu( "MainMenu", NAME_None, "Help", LOCTEXT("HelpMenu", "Help"), LOCTEXT("HelpMenu_ToolTip", "Open the help menu") )
```

<a id="sym-1056300"></a>

## FMainMenu::RegisterFileProjectMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 503 · function

```
void FMainMenu::RegisterFileProjectMenu()
```

AST · строки 503–544

```
505 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
506 Объявляет — UToolMenu* MainTabFileMenu = ToolMenus->ExtendMenu("MainFrame.MainTabMenu.File");
507 Объявляет — FToolMenuSection& Section = MainTabFileMenu->AddSection("FileProject", LOCTEXT("ProjectHeading", "Project"));
509 Если (GetDefault<UEditorStyleSettings>()->bShowProjectMenus)
511   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().NewProject)
512   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().OpenProject)
529   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().ZipUpProject)
530   Вызывает Section.AddMenuEntry(FMainFrameCommands::Get().OpenCurrentProjectDirectory)
532   Если (FMainFrameActionCallbacks::RecentProjects.Num() > 0)
534     Вызывает Section.AddSubMenu( "RecentProjects", LOCTEXT("SwitchProjectSubMenu", "Recent Projects"), LOCTEXT("SwitchProjectSubMenu_ToolTip", "Select a project to switch to"), FNewToolMenuDelegate::CreateStatic(&FRecentProjectsMenu::MakeMenu), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.RecentProjects") )
```

<a id="sym-1056301"></a>

## FMainMenu::RegisterToolsMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 546 · function

```
void FMainMenu::RegisterToolsMenu()
```

AST · строки 546–738

```
548 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("MainFrame.MainMenu.Tools");
549 Объявляет — FToolMenuSection& Section = Menu->AddSection("Programming", LOCTEXT("ProgrammingHeading", "Programming"));
552 Объявляет — FText ShortIDEName = FSourceCodeNavigation::GetSelectedSourceCodeIDE();
553 Объявляет — FSlateIcon OpenIDEIcon = FSourceCodeNavigation::GetOpenSourceCodeIDEIcon();
554 Объявляет — FSlateIcon RefreshIDEIcon = FSourceCodeNavigation::GetRefreshSourceCodeIDEIcon();
556 Вызывает Section.AddMenuEntry( FMainFrameCommands::Get().AddCodeToProject, TAttribute<FText>(), FText::Format(LOCTEXT("AddCodeToProjectTooltip", "Adds C++ code to the project. The code can only be compiled if you have {0} installed."), ShortIDEName) )
561 Вызывает Section.AddDynamicEntry("CodeProject", FNewToolMenuSectionDelegate::CreateLambda([ShortIDEName, RefreshIDEIcon, OpenIDEIcon](FToolMenuSection& InSection) { if (FSourceCodeNavigation::DoesModuleSolutionExist()) { InSection.AddMenuEntry( FMainFrameCommands::Get().RefreshCodeProject, FText::Format(LOCTEXT("RefreshCodeProjectLabel", "Refresh {0} Project"), ShortIDEName), FText::Format(LOCTEXT("RefreshCodeProjectTooltip", "Refreshes your C++ code project in {0}."), ShortIDEName), RefreshIDEIcon ); } else { InSection.AddMenuEntry( FMainFrameCommands::Get().RefreshCodeProject, FText::Format(LOCTEXT("GenerateCodeProjectLabel", "Generate {0} Project"), ShortIDEName), FText::Format(LOCTEXT("GenerateCodeProjectTooltip", "Generates your C++ code project in {0}."), ShortIDEName), OpenIDEIcon ); } }))
581 Вызывает Section.AddMenuEntry( FMainFrameCommands::Get().OpenIDE, FText::Format(LOCTEXT("OpenIDELabel", "Open {0}"), ShortIDEName), FText::Format(LOCTEXT("OpenIDETooltip", "Opens your C++ code in {0}."), ShortIDEName), OpenIDEIcon )
590 Вызывает Menu->AddDynamicSection("TabManagerSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (USlateTabManagerContext* TabManagerContext = InMenu->FindContext<USlateTabManagerContext>()) { TSharedPtr<FTabManager> TabManager = TabManagerContext->TabManager.Pin(); if (TabManager.IsValid()) { // General tabs const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure(); UE::MainMenu::Private::PopulateTabSpawnerToolMenu(TabManager, InMenu, MenuStructure.GetToolsStructureRoot(), true); } } }))
609 Объявляет — const bool bTranslationPicker = GetDefault<UEditorExperimentalSettings>()->bEnableTranslationPicker;
613 Объявляет — FToolMenuSection& ExperimentalSection = Menu->AddSection("ExperimentalTabSpawners", LOCTEXT("ExperimentalTabSpawnersHeading", "Experimental"));
616 Если (bTranslationPicker)
618   Вызывает ExperimentalSection.AddMenuEntry( "TranslationPicker", LOCTEXT("TranslationPickerMenuItem", "Translation Picker"), LOCTEXT("TranslationPickerMenuItemToolTip", "Launch the Translation Picker to Modify Editor Translations"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "TranslationPicker.MenuIcon"), FUIAction(FExecuteAction::CreateLambda( []() { FModuleManager::Get().LoadModuleChecked("TranslationEditor"); ITranslationEditor::OpenTranslationPicker(); })) )
636 Объявляет — FToolMenuSection& SourceControlSection = Menu->AddSection("Source Control", LOCTEXT("SourceControlHeading", "Revision Control"));
638 Вызывает SourceControlSection.AddDynamicEntry("SubmitTab", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); // Access to the legacy 'Submit Files' dialog. Git / Subversion require this. if (SourceControlModule.IsEnabled() && !SourceControlModule.GetProvider().UsesChangelists() && SourceControlModule.GetProvider().GetName() != SourceControlProviders::GetUrcProviderName()) { InSection.AddMenuEntry( FMainFrameCommands::Get().SubmitContent, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Submit") ); } }))
655 Вызывает SourceControlSection.AddDynamicEntry("ChangelistsTab", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); if (SourceControlModule.GetProvider().UsesChangelists() || SourceControlModule.GetProvider().UsesUncontrolledChangelists()) { InSection.AddMenuEntry( FMainFrameCommands::Get().ViewChangelists, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.ChangelistsTab") ); } }))
670 Вызывает SourceControlSection.AddDynamicEntry("SnapshotHistoryTab", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); if (SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName()) { InSection.AddMenuEntry( FMainFrameCommands::Get().ViewSnapshotHistory, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.SnapshotHistoryTab") ); } }))
685 Вызывает SourceControlSection.AddDynamicEntry("BranchExplorerTab", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); if (SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName()) { InSection.AddMenuEntry( FMainFrameCommands::Get().ViewBranchExplorer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.BranchExplorerTab") ); } }))
700 Вызывает SourceControlSection.AddDynamicEntry("CheckOutModifiedFilesTab", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); if (SourceControlModule.GetProvider().UsesCheckout()) { InSection.AddMenuEntry( FMainFrameCommands::Get().CheckOutModifiedFiles, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.CheckOut") ); } }))
715 Вызывает SourceControlSection.AddDynamicEntry("ConnectToSourceControl", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { ISourceControlModule& SourceControlModule = ISourceControlModule::Get(); if (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable()) { InSection.AddMenuEntry( FMainFrameCommands::Get().ChangeSourceControlSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.ChangeSettings") ); } else { InSection.AddMenuEntry( FMainFrameCommands::Get().ConnectToSourceControl, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.Connect") ); } }))
```

<a id="sym-1056302"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660502

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 562 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660502(FToolMenuSection& InSection)
```

Лямбда AST · строки 562–579

```
561 Захват лямбды — [ShortIDEName, RefreshIDEIcon, OpenIDEIcon]
563 Если (FSourceCodeNavigation::DoesModuleSolutionExist())
565   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().RefreshCodeProject, FText::Format(LOCTEXT("RefreshCodeProjectLabel", "Refresh {0} Project"), ShortIDEName), FText::Format(LOCTEXT("RefreshCodeProjectTooltip", "Refreshes your C++ code project in {0}."), ShortIDEName), RefreshIDEIcon )
571 Иначе
573   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().RefreshCodeProject, FText::Format(LOCTEXT("GenerateCodeProjectLabel", "Generate {0} Project"), ShortIDEName), FText::Format(LOCTEXT("GenerateCodeProjectTooltip", "Generates your C++ code project in {0}."), ShortIDEName), OpenIDEIcon )
```

<a id="sym-1056303"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660602

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 591 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660602(UToolMenu* InMenu)
```

Лямбда AST · строки 591–602

```
590 Захват лямбды — []
592 Если (USlateTabManagerContext* TabManagerContext = InMenu->FindContext<USlateTabManagerContext>())
594   Объявляет — TSharedPtr<FTabManager> TabManager = TabManagerContext->TabManager.Pin();
595   Если (TabManager.IsValid())
598     Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
599     Вызывает UE::MainMenu::Private::PopulateTabSpawnerToolMenu(TabManager, InMenu, MenuStructure.GetToolsStructureRoot(), true)
```

<a id="sym-1056304"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660702

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 625 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660702()
```

Лямбда AST · строки 625–628

```
624 Захват лямбды — []
626 Вызывает FModuleManager::Get().LoadModuleChecked("TranslationEditor")
627 Вызывает ITranslationEditor::OpenTranslationPicker()
```

<a id="sym-1056305"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660802

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 639 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660802(FToolMenuSection& InSection)
```

Лямбда AST · строки 639–653

```
638 Захват лямбды — []
640 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
643 Если (SourceControlModule.IsEnabled() && !SourceControlModule.GetProvider().UsesChangelists() && SourceControlModule.GetProvider().GetName() != SourceControlProviders::GetUrcProviderName())
646   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().SubmitContent, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Submit") )
```

<a id="sym-1056306"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660902

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 656 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660902(FToolMenuSection& InSection)
```

Лямбда AST · строки 656–668

```
655 Захват лямбды — []
657 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
659 Если (SourceControlModule.GetProvider().UsesChangelists() || SourceControlModule.GetProvider().UsesUncontrolledChangelists())
661   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().ViewChangelists, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.ChangelistsTab") )
```

<a id="sym-1056307"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660a02

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 671 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 671–683

```
670 Захват лямбды — []
672 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
674 Если (SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
676   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().ViewSnapshotHistory, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.SnapshotHistoryTab") )
```

<a id="sym-1056308"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660b02

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 686 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660b02(FToolMenuSection& InSection)
```

Лямбда AST · строки 686–698

```
685 Захват лямбды — []
687 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
689 Если (SourceControlModule.GetProvider().GetName() == SourceControlProviders::GetUrcProviderName())
691   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().ViewBranchExplorer, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.BranchExplorerTab") )
```

<a id="sym-1056309"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660c02

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 701 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660c02(FToolMenuSection& InSection)
```

Лямбда AST · строки 701–713

```
700 Захват лямбды — []
702 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
704 Если (SourceControlModule.GetProvider().UsesCheckout())
706   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().CheckOutModifiedFiles, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.CheckOut") )
```

<a id="sym-1056310"></a>

## FMainMenu::RegisterToolsMenu::__anona695c8660d02

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 716 · function

```
FMainMenu::RegisterToolsMenu::__anona695c8660d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 716–737

```
715 Захват лямбды — []
717 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
719 Если (SourceControlModule.IsEnabled() && SourceControlModule.GetProvider().IsAvailable())
721   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().ChangeSourceControlSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.ChangeSettings") )
728 Иначе
730   Вызывает InSection.AddMenuEntry( FMainFrameCommands::Get().ConnectToSourceControl, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FRevisionControlStyleManager::Get().GetStyleSetName(), "RevisionControl.Actions.Connect") )
```

<a id="sym-1056311"></a>

## FMainMenu::RegisterExitMenuItems

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 740 · function

```
void FMainMenu::RegisterExitMenuItems()
```

AST · строки 740–755

```
742 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
744 Объявляет — UToolMenu* MainTabFileMenu = ToolMenus->RegisterMenu("MainFrame.MainTabMenu.File", "MainFrame.MainMenu.File");
748 Ветка препроцессора — #if !PLATFORM_MAC // Handled by app's menu in menu bar
750   Объявляет — FToolMenuSection& Section = MainTabFileMenu->AddSection("Exit", LOCTEXT("Exit", "Exit"), FToolMenuInsert("FileProject", EToolMenuInsertType::After));
751   Вызывает Section.AddSeparator("Exit")
752   Вызывает Section.AddMenuEntry( FMainFrameCommands::Get().Exit )
```

<a id="sym-1056312"></a>

## FMainMenu::RegisterNomadMainMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.cpp, строка 757 · function

```
void FMainMenu::RegisterNomadMainMenu()
```

AST · строки 757–765

```
759 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
760 Объявляет — static const FName NomadMainMenuName("MainFrame.NomadMainMenu");
761 Если (!ToolMenus->IsMenuRegistered(NomadMainMenuName))
763   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(NomadMainMenuName, "MainFrame.MainMenu");
```

<a id="sym-1056313"></a>

## FMainMenu::MakeMainMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 29 · prototype

```
TSharedRef<SWidget> FMainMenu::MakeMainMenu(const TSharedPtr<FTabManager> & TabManager,const FName MenuName,FToolMenuContext & ToolMenuContext)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056298)

Комментарий исходника

```
Static: Creates a widget for the main menu bar.

@param TabManager Create the workspace menu based on this tab manager.
@param MenuName Identifier associated with the menu.
@return ToolMenuContext Context containing state.
```

<a id="sym-1056314"></a>

## FMainMenu::RegisterMainMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 34 · prototype

```
void FMainMenu::RegisterMainMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056299)

Комментарий исходника

```
Static: Registers main menu with menu system.
```

<a id="sym-1056315"></a>

## FMainMenu::RegisterFileMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 42 · prototype

```
void FMainMenu::RegisterFileMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056288)

Комментарий исходника

```
Called to fill the file menu's content.
```

<a id="sym-1056316"></a>

## FMainMenu::RegisterEditMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 47 · prototype

```
void FMainMenu::RegisterEditMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056289)

Комментарий исходника

```
Called to fill the edit menu's content.
```

<a id="sym-1056317"></a>

## FMainMenu::RegisterWindowMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 52 · prototype

```
void FMainMenu::RegisterWindowMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056294)

Комментарий исходника

```
Called to fill the app menu's content.
```

<a id="sym-1056318"></a>

## FMainMenu::RegisterToolsMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 57 · prototype

```
void FMainMenu::RegisterToolsMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056301)

Комментарий исходника

```
Called to fill the app menu's content.
```

<a id="sym-1056319"></a>

## FMainMenu::RegisterHelpMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 62 · prototype

```
void FMainMenu::RegisterHelpMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056297)

Комментарий исходника

```
Called to fill the help menu's content.
```

<a id="sym-1056320"></a>

## FMainMenu::RegisterFileProjectMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 67 · prototype

```
void FMainMenu::RegisterFileProjectMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056300)

Комментарий исходника

```
Called to fill the file menu's content.
```

<a id="sym-1056321"></a>

## FMainMenu::RegisterExitMenuItems

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 72 · prototype

```
void FMainMenu::RegisterExitMenuItems()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056311)

Комментарий исходника

```
Called to fill the file menu's recent and exit content.
```

<a id="sym-1056322"></a>

## FMainMenu::RegisterNomadMainMenu

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 77 · prototype

```
void FMainMenu::RegisterNomadMainMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056312)

Комментарий исходника

```
Called to fill the main menu for nomad tabs (these tabs generally have a less menu options)
```

<a id="sym-1056323"></a>

## FMainMenu::OpenProjectLauncher

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 83 · function

```
void FMainMenu::OpenProjectLauncher()
```

AST · строки 83–86

```
85 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName(TEXT("LegacyProjectLauncher")))
```

<a id="sym-1056324"></a>

## FMainMenu::OpenVisualLogger

Source/Editor/MainFrame/Private/Menus/MainMenu.h, строка 92 · function

```
void FMainMenu::OpenVisualLogger()
```

AST · строки 92–96

```
94 Вызывает FModuleManager::Get().LoadModuleChecked<IModuleInterface>("LogVisualizer")
95 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName(TEXT("VisualLogger")))
```

<a id="sym-1056325"></a>

## FRecentProjectsMenu::MakeMenu

Source/Editor/MainFrame/Private/Menus/RecentProjectsMenu.h, строка 26 · function

```
void FRecentProjectsMenu::MakeMenu(UToolMenu * Menu)
```

AST · строки 26–45

```
28 Цикл — for ( int32 ProjectIndex = 0; ProjectIndex < FMainFrameActionCallbacks::RecentProjects.Num() && ProjectIndex < FMainFrameCommands::Get().SwitchProjectCommands.Num(); ++ProjectIndex )
31   Объявляет — const FString& ProjectName = FMainFrameActionCallbacks::RecentProjects[ ProjectIndex ].ProjectName;
33   Если (( IFileManager::Get().FileSize(*ProjectName) <= 0 ) || ( FPaths::GetProjectFilePath() == ProjectName ))
37     Переходит к следующей итерации — continue;
40   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Recent");
41   Объявляет — const FText DisplayName = FText::FromString( FPaths::GetBaseFilename(*ProjectName) );
42   Объявляет — const FText Tooltip = FText::FromString( IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*ProjectName) );
43   Записывает в Section.AddMenuEntry( FMainFrameCommands::Get().SwitchProjectCommands[ ProjectIndex ], DisplayName, Tooltip ).Name значение NAME_None
```

<a id="sym-1056326"></a>

## SSaveLayoutDialog::SLATE_BEGIN_ARGS

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 53 · function

```
SSaveLayoutDialog::SLATE_BEGIN_ARGS(SSaveLayoutDialog)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1056327"></a>

## SSaveLayoutDialog::SSaveLayoutDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 57 · prototype

```
SLATE_END_ARGS () SSaveLayoutDialog::SSaveLayoutDialog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1056328"></a>

## SSaveLayoutDialog::~SSaveLayoutDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 59 · prototype

```
SSaveLayoutDialog::~SSaveLayoutDialog()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056347)

<a id="sym-1056329"></a>

## SSaveLayoutDialog::Construct

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 61 · prototype

```
void SSaveLayoutDialog::Construct(const FArguments & InArgs,const TSharedRef<FSaveLayoutDialogParams> & InSaveLayoutDialogParams)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056348)

<a id="sym-1056330"></a>

## SSaveLayoutDialog::GetFileNameText

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 64 · prototype

```
FText SSaveLayoutDialog::GetFileNameText() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056349)

<a id="sym-1056331"></a>

## SSaveLayoutDialog::GetNameErrorLabelVisibility

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 67 · prototype

```
EVisibility SSaveLayoutDialog::GetNameErrorLabelVisibility() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056350)

Комментарий исходника

```
Gets the visibility of the name error label
```

<a id="sym-1056332"></a>

## SSaveLayoutDialog::GetNameErrorLabelText

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 70 · prototype

```
FText SSaveLayoutDialog::GetNameErrorLabelText() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056351)

Комментарий исходника

```
Gets the text to display in the name error label
```

<a id="sym-1056333"></a>

## SSaveLayoutDialog::OnLayoutNameTextCommited

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 73 · prototype

```
void SSaveLayoutDialog::OnLayoutNameTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056352)

Комментарий исходника

```
Fired when the layout name box text is committed
```

<a id="sym-1056334"></a>

## SSaveLayoutDialog::OnLayoutDescriptionTextCommited

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 76 · prototype

```
void SSaveLayoutDialog::OnLayoutDescriptionTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056353)

Комментарий исходника

```
Fired when the layout description box text is committed
```

<a id="sym-1056335"></a>

## SSaveLayoutDialog::IsConfirmButtonEnabled

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 79 · prototype

```
bool SSaveLayoutDialog::IsConfirmButtonEnabled() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056354)

Комментарий исходника

```
Determines if the Save button is enabled.
```

<a id="sym-1056336"></a>

## SSaveLayoutDialog::OnConfirmClicked

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 82 · prototype

```
FReply SSaveLayoutDialog::OnConfirmClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056355)

Комментарий исходника

```
Handler for when the Save button is clicked
```

<a id="sym-1056337"></a>

## SSaveLayoutDialog::OnCancelClicked

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 85 · prototype

```
FReply SSaveLayoutDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056356)

Комментарий исходника

```
Handler for when the cancel button is clicked
```

<a id="sym-1056338"></a>

## SSaveLayoutDialog::CommitObjectPathForSave

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 88 · prototype

```
void SSaveLayoutDialog::CommitObjectPathForSave()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056357)

Комментарий исходника

```
Used to commit the object path used for saving in this dialog
```

<a id="sym-1056339"></a>

## SSaveLayoutDialog::CloseDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 91 · prototype

```
void SSaveLayoutDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056358)

Комментарий исходника

```
Closes this dialog
```

<a id="sym-1056340"></a>

## SSaveLayoutDialog::IsValidFilePathForCreation

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 93 · prototype

```
bool SSaveLayoutDialog::IsValidFilePathForCreation(const FString & FilePath,const FString & FileName,FText & OutErrorMessage,bool bAllowExistingAsset=true) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056359)

<a id="sym-1056341"></a>

## SSaveLayoutDialog::UpdateInputValidity

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 95 · prototype

```
void SSaveLayoutDialog::UpdateInputValidity()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056360)

<a id="sym-1056342"></a>

## FSaveLayoutDialogParams::FSaveLayoutDialogParams

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 118 · function

```
FSaveLayoutDialogParams::FSaveLayoutDialogParams(const FString & InDefaultDirectory,const FString & InFileExtension,const TArray<FName> & InLayoutNames,const TArray<FName> & InLayoutDescriptions)
```

AST · строки 118–124

```
119 Инициализирует — : DefaultDirectory(InDefaultDirectory) , FileExtension(InFileExtension) , LayoutNames(InLayoutNames) , LayoutDescriptions(InLayoutDescriptions)
123 Пустое тело функции.
```

<a id="sym-1056343"></a>

## FSaveLayoutDialogUtils::SanitizeText

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 126 · function

```
void FSaveLayoutDialogUtils::SanitizeText(FString & InOutString)
```

AST · строки 126–136

```
129 Перебор — for (TCHAR& InOutChar : InOutString)
131   Если (!FChar::IsAlnum(InOutChar))
133     Записывает в InOutChar значение '_'
```

<a id="sym-1056344"></a>

## FSaveLayoutDialogUtils::OverrideLayoutDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 138 · function

```
bool FSaveLayoutDialogUtils::OverrideLayoutDialog(const FString & LayoutIniFileName)
```

AST · строки 138–146

```
141 Объявляет — const FText TextFileNameToRemove = FText::FromString(FPaths::GetBaseFilename(LayoutIniFileName));
142 Объявляет — const FText TextBody = FText::Format( LOCTEXT("ActionOverrideLayoutMsg", "Are you sure you want to permanently override the layout profile \"{0}\" with the current layout profile? This action cannot be undone."), TextFileNameToRemove);
144 Объявляет — const FText TextTitle = FText::Format(LOCTEXT("OverrideUILayout_Title", "Override UI Layout \"{0}\"?"), TextFileNameToRemove);
145 Возвращает (EAppReturnType::Ok == FMessageDialog::Open(EAppMsgType::OkCancel, TextBody, TextTitle))
```

<a id="sym-1056345"></a>

## FSaveLayoutDialogUtils::CreateSaveLayoutAsDialogInStandaloneWindow

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 148 · function

```
bool FSaveLayoutDialogUtils::CreateSaveLayoutAsDialogInStandaloneWindow(const TSharedRef<FSaveLayoutDialogParams> & InSaveLayoutDialogParams)
```

AST · строки 148–175

```
151 Объявляет — TSharedRef<SSaveLayoutDialog> SaveLayoutDialog = SNew(SSaveLayoutDialog, InSaveLayoutDialogParams);
154 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("GenericAssetDialogWindowHeader", "Save Layout As")) .SizingRule(ESizingRule::Autosized);
159 Вызывает DialogWindow->SetContent(SaveLayoutDialog)
162 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
163 Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
164 Если (MainFrameParentWindow.IsValid())
167   Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, MainFrameParentWindow.ToSharedRef())
168   Возвращает true
170 Иначе
172   Вызывает ensureMsgf(false, TEXT("Could not create \"Save Layout As...\" dialog, this should never happen."))
173   Возвращает false
```

<a id="sym-1056346"></a>

## SSaveLayoutDialog::SSaveLayoutDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 177 · function

```
SSaveLayoutDialog::SSaveLayoutDialog()
```

AST · строки 177–180

```
178 Инициализирует — : bLastInputValidityCheckSuccessful(false)
179 Пустое тело функции.
```

<a id="sym-1056347"></a>

## SSaveLayoutDialog::~SSaveLayoutDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 182 · function

```
SSaveLayoutDialog::~SSaveLayoutDialog()
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-1056348"></a>

## SSaveLayoutDialog::Construct

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 186 · function

```
void SSaveLayoutDialog::Construct(const FArguments & InArgs,const TSharedRef<FSaveLayoutDialogParams> & InSaveLayoutDialogParams)
```

AST · строки 186–303

```
188 Записывает в SaveLayoutDialogParams значение InSaveLayoutDialogParams
191 Записывает в DefaultDirectory значение SaveLayoutDialogParams->DefaultDirectory
194 Если (SaveLayoutDialogParams->LayoutNames.Num() > 0)
196   Вызывает ensureMsgf(SaveLayoutDialogParams->LayoutNames.Num() == 1, TEXT("This code is only ready for SaveLayoutDialogParams->LayoutNames.Num() == 1."))
197   Записывает в CurrentlyEnteredLayoutName значение SaveLayoutDialogParams->LayoutNames[0]
198   Вызывает UpdateInputValidity()
200 Если (SaveLayoutDialogParams->LayoutDescriptions.Num() > 0)
202   Вызывает ensureMsgf(SaveLayoutDialogParams->LayoutDescriptions.Num() == 1, TEXT("This code is only ready for LayoutNames.Num() == 1."))
203   Записывает в CurrentlyEnteredLayoutDescription значение SaveLayoutDialogParams->LayoutDescriptions[0]
206 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.0f) [ SNew(SBox) .WidthOverride(600.f) [ // Layout Name SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SGridPanel) .FillColumn(1, 1.0f) +SGridPanel::Slot(0,0) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LayoutNameBoxLabel", "Name")) .Margin(FMargin(0, 0, 8, 8)) ] +SGridPanel::Slot(0,1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LayoutDescriptionBoxLabel", "Description")) .Margin(FMargin(0, 0, 8, 8)) ] +SGridPanel::Slot(1,0) .Padding(0, 0, 0, 8) [ SNew(SEditableTextBox) .Text(FText::FromString(CurrentlyEnteredLayoutName.ToString())) .OnTextCommitted(this, &SSaveLayoutDialog::OnLayoutNameTextCommited) .OnTextChanged(this, &SSaveLayoutDialog::OnLayoutNameTextCommited, ETextCommit::Default) .SelectAllTextWhenFocused(true) ] +SGridPanel::Slot(1,1) .Padding(0, 0, 0, 8) [ SNew(SEditableTextBox) .Text(FText::FromString(CurrentlyEnteredLayoutDescription.ToString())) .HintText(LOCTEXT("LayoutDescriptionInputBoxHintText", "Optional")) .OnTextCommitted(this, &SSaveLayoutDialog::OnLayoutDescriptionTextCommited) .OnTextChanged(this, &SSaveLayoutDialog::OnLayoutDescriptionTextCommited, ETextCommit::Default) .SelectAllTextWhenFocused(true) ] ] + SVerticalBox::Slot() .AutoHeight() [ // Constant height, whether the label is visible or not SNew(SBox) .HeightOverride(20.f) [ SNew(SBorder) .Visibility( this, &SSaveLayoutDialog::GetNameErrorLabelVisibility ) .BorderImage( FAppStyle::GetBrush("AssetDialog.ErrorLabelBorder") ) .Content() [ SNew(STextBlock) .Text( this, &SSaveLayoutDialog::GetNameErrorLabelText ) .ToolTipText(this, &SSaveLayoutDialog::GetNameErrorLabelText) ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(0,0,8,0) [ SNew(SPrimaryButton) .Text(LOCTEXT("SaveLayoutDialogSaveButton", "Save")) .IsEnabled(this, &SSaveLayoutDialog::IsConfirmButtonEnabled) .OnClicked(this, &SSaveLayoutDialog::OnConfirmClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("SaveLayoutDialogCancelButton", "Cancel")) .OnClicked(this, &SSaveLayoutDialog::OnCancelClicked) ] ] ] ] ]
```

<a id="sym-1056349"></a>

## SSaveLayoutDialog::GetFileNameText

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 305 · function

```
FText SSaveLayoutDialog::GetFileNameText() const
```

Возвращает результат FText::FromString с аргументами FinalFileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает FText::FromString(FinalFileName)
```

<a id="sym-1056350"></a>

## SSaveLayoutDialog::GetNameErrorLabelVisibility

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 310 · function

```
EVisibility SSaveLayoutDialog::GetNameErrorLabelVisibility() const
```

AST · строки 310–313

```
312 Возвращает GetNameErrorLabelText().IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1056351"></a>

## SSaveLayoutDialog::GetNameErrorLabelText

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 315 · function

```
FText SSaveLayoutDialog::GetNameErrorLabelText() const
```

AST · строки 315–323

```
317 Если (!bLastInputValidityCheckSuccessful)
319   Возвращает LastInputValidityErrorText
322 Возвращает FText::GetEmpty()
```

<a id="sym-1056352"></a>

## SSaveLayoutDialog::OnLayoutNameTextCommited

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 325 · function

```
void SSaveLayoutDialog::OnLayoutNameTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 325–334

```
327 Записывает в CurrentlyEnteredLayoutName значение FName(InText.ToString())
328 Вызывает UpdateInputValidity()
330 Если (InCommitType == ETextCommit::OnEnter)
332   Вызывает CommitObjectPathForSave()
```

<a id="sym-1056353"></a>

## SSaveLayoutDialog::OnLayoutDescriptionTextCommited

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 336 · function

```
void SSaveLayoutDialog::OnLayoutDescriptionTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 336–344

```
338 Записывает в CurrentlyEnteredLayoutDescription значение FName(InText.ToString())
340 Если (InCommitType == ETextCommit::OnEnter)
342   Вызывает CommitObjectPathForSave()
```

<a id="sym-1056354"></a>

## SSaveLayoutDialog::IsConfirmButtonEnabled

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 346 · function

```
bool SSaveLayoutDialog::IsConfirmButtonEnabled() const
```

AST · строки 346–349

```
348 Возвращает bLastInputValidityCheckSuccessful
```

<a id="sym-1056355"></a>

## SSaveLayoutDialog::OnConfirmClicked

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 351 · function

```
FReply SSaveLayoutDialog::OnConfirmClicked()
```

AST · строки 351–355

```
353 Вызывает CommitObjectPathForSave()
354 Возвращает FReply::Handled()
```

<a id="sym-1056356"></a>

## SSaveLayoutDialog::OnCancelClicked

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 357 · function

```
FReply SSaveLayoutDialog::OnCancelClicked()
```

AST · строки 357–370

```
359 Записывает в bLastInputValidityCheckSuccessful значение false
360 Если (SaveLayoutDialogParams.IsValid())
362   Записывает в SaveLayoutDialogParams->bWereFilesSelected значение false
363   Вызывает SaveLayoutDialogParams->LayoutFilePaths.Empty()
364   Вызывает SaveLayoutDialogParams->LayoutNames.Empty()
365   Вызывает SaveLayoutDialogParams->LayoutDescriptions.Empty()
368 Вызывает CloseDialog()
369 Возвращает FReply::Handled()
```

<a id="sym-1056357"></a>

## SSaveLayoutDialog::CommitObjectPathForSave

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 372 · function

```
void SSaveLayoutDialog::CommitObjectPathForSave()
```

AST · строки 372–404

```
375 Если (bLastInputValidityCheckSuccessful)
378   Если (SaveLayoutDialogParams.IsValid())
381     Если (FPaths::FileExists(FinalFilePath) && !FSaveLayoutDialogUtils::OverrideLayoutDialog(FinalFilePath))
383       Завершает вызов без значения
386     Записывает в SaveLayoutDialogParams->bWereFilesSelected значение bLastInputValidityCheckSuccessful
387     Вызывает SaveLayoutDialogParams->LayoutFilePaths.Empty()
388     Вызывает SaveLayoutDialogParams->LayoutNames.Empty()
389     Вызывает SaveLayoutDialogParams->LayoutDescriptions.Empty()
390     Если (SaveLayoutDialogParams->bWereFilesSelected)
392       Вызывает SaveLayoutDialogParams->LayoutFilePaths.Emplace(FinalFilePath)
393       Вызывает SaveLayoutDialogParams->LayoutNames.Emplace(CurrentlyEnteredLayoutName)
394       Вызывает SaveLayoutDialogParams->LayoutDescriptions.Emplace(CurrentlyEnteredLayoutDescription)
397   Иначе
399     Вызывает ensureMsgf(false, TEXT("SaveLayoutDialogParams should never be a nullptr at this point, it is ideally initialized in the Construct() class."))
402   Вызывает CloseDialog()
```

<a id="sym-1056358"></a>

## SSaveLayoutDialog::CloseDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 406 · function

```
void SSaveLayoutDialog::CloseDialog()
```

AST · строки 406–414

```
408 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
410 Если (ContainingWindow.IsValid())
412   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-1056359"></a>

## SSaveLayoutDialog::IsValidFilePathForCreation

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 416 · function

```
bool SSaveLayoutDialog::IsValidFilePathForCreation(const FString & FilePath,const FString & FileName,FText & OutErrorMessage,bool bAllowExistingAsset) const
```

AST с фрагментами · строки 416–467

```
419 Если (!FFileHelper::IsFilenameValidForSaving(FileName, OutErrorMessage))
422   Возвращает false
426 Если (!FName::IsValidXName(FileName, INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, &OutErrorMessage))
429   Возвращает false
433 Если (FilePath.Len() >= NAME_SIZE)
436   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("SaveLayoutNameTooLong", "This layout file name is too long ({0} characters), the maximum is {1}. Please choose a shorter name. File name: {2}"), FText::AsNumber(FilePath.Len()), FText::AsNumber(NAME_SIZE - 1), FText::FromString(FilePath))
439   Возвращает false
443 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(FilePath);
444 Если (FullPath.Len() >= FPlatformMisc::GetMaxPathLength())
447   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("SaveLayoutFullPathTooLong", "The full path for the asset is too long ({0} characters), the maximum is {1}. Please choose a shorter name or create it in a shallower folder structure. Full path: {2}"), FText::AsNumber(FullPath.Len()), FText::AsNumber(FPlatformMisc::GetMaxPathLength() - 1), FText::FromString(FullPath))
450   Возвращает false
454 Если (!bAllowExistingAsset)
456   Если (FPaths::FileExists(FilePath))
459     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("SaveLayoutAlreadyExists", "An asset already exists at this location with the name '{0}'."), FText::FromString(FileName))
462     Возвращает false
466 Возвращает true
```

<a id="sym-1056360"></a>

## SSaveLayoutDialog::UpdateInputValidity

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.cpp, строка 469 · function

```
void SSaveLayoutDialog::UpdateInputValidity()
```

AST · строки 469–501

```
472 Записывает в FinalFileName значение CurrentlyEnteredLayoutName.ToString()
473 Вызывает FSaveLayoutDialogUtils::SanitizeText(FinalFileName)
475 Обновляет FinalFilePath операцией = // Folder с (DefaultDirectory.Right(1) == TEXT("/") ? DefaultDirectory : DefaultDirectory + TEXT("/")) // FileName + Extension + (FinalFileName.Len() > SaveLayoutDialogParams->FileExtension.Len() && FinalFileName.Right(3) == SaveLayoutDialogParams->FileExtension ? FinalFileName : FinalFileName + SaveLayoutDialogParams->FileExtension)
483 Записывает в bLastInputValidityCheckSuccessful значение true
486 Если (FinalFileName.IsEmpty())
488   Записывает в bLastInputValidityCheckSuccessful значение false
489   Записывает в LastInputValidityErrorText значение FText::GetEmpty()
492 Если (bLastInputValidityCheckSuccessful)
494   Объявляет — FText ErrorMessage;
495   Если (!IsValidFilePathForCreation(FinalFilePath, FinalFileName, ErrorMessage))
497     Записывает в bLastInputValidityCheckSuccessful значение false
498     Записывает в LastInputValidityErrorText значение ErrorMessage
```

<a id="sym-1056361"></a>

## FSaveLayoutDialogParams::FSaveLayoutDialogParams

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.h, строка 19 · prototype

```
FSaveLayoutDialogParams::FSaveLayoutDialogParams(const FString & InDefaultDirectory,const FString & InFileExtension,const TArray<FName> & LayoutNames=TArray<FName> (),const TArray<FName> & LayoutDescriptions=TArray<FName> ())
```

[Разбор связанной реализации](symbols-1057.md#sym-1056342)

Комментарий исходника

```
The constructor only contains the variables that FSaveLayoutDialogUtils::CreateSaveLayoutAsDialogInStandaloneWindow will need. The rest will be overriden.
```

<a id="sym-1056362"></a>

## FSaveLayoutDialogUtils::SanitizeText

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.h, строка 62 · prototype

```
void FSaveLayoutDialogUtils::SanitizeText(FString & InOutString)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056343)

Комментарий исходника

```
Any special character (i.e., any non-alphanumeric character) will be turned into an underscore.
```

<a id="sym-1056363"></a>

## FSaveLayoutDialogUtils::OverrideLayoutDialog

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.h, строка 69 · prototype

```
bool FSaveLayoutDialogUtils::OverrideLayoutDialog(const FString & LayoutIniFileName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056344)

Комментарий исходника

```
It will show a text asking whether you wanna override the existing UI Layout ini file.
@param LayoutIniFileName The file path that might be overridden.
@return True if the user agrees on overriding the file, false otherwise.
```

<a id="sym-1056364"></a>

## FSaveLayoutDialogUtils::CreateSaveLayoutAsDialogInStandaloneWindow

Source/Editor/MainFrame/Private/Menus/SaveLayoutDialog.h, строка 78 · prototype

```
bool FSaveLayoutDialogUtils::CreateSaveLayoutAsDialogInStandaloneWindow(const TSharedRef<FSaveLayoutDialogParams> & InSaveLayoutDialogParams)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056345)

Комментарий исходника

```
Self-contained function that creates a standalone SWindow, the SSaveLayoutDialog widget, and that blocks the thread until the dialog is finished
@param InSaveLayoutDialogParams The FSaveLayoutDialogParams parameters used in the construction of SSaveLayoutDialog. Looking at its values:
    1) DefaultDirectory and FileExtension will only be read.
    2) bWereFilesSelected and LayoutFilePaths will only be written (i.e., their initial value will be overridden).
    3) LayoutNames and LayoutDescriptions will only be written, but their initial values will also be used as default.
```

<a id="sym-1056365"></a>

## FSettingsMenu::MakeMenu

Source/Editor/MainFrame/Private/Menus/SettingsMenu.h, строка 32 · function

```
void FSettingsMenu::MakeMenu(UToolMenu * MenuBuilder,FName SettingsContainerName)
```

AST · строки 32–84

```
34 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
36 Если (SettingsModule == nullptr)
38   Завершает вызов без значения
41 Объявляет — ISettingsContainerPtr SettingsContainer = SettingsModule->GetContainer(SettingsContainerName);
43 Если (!SettingsContainer.IsValid())
45   Завершает вызов без значения
48 Объявляет — TArray<ISettingsCategoryPtr> SettingsCategories;
50 Если (SettingsContainer->GetCategories(SettingsCategories) == 0)
52   Завершает вызов без значения
55 Цикл — for (int32 CategoryIndex = 0; CategoryIndex < SettingsCategories.Num(); ++CategoryIndex)
57   Объявляет — ISettingsCategoryPtr SettingsCategory = SettingsCategories[CategoryIndex];
58   Объявляет — TArray<ISettingsSectionPtr> SettingsSections;
60   Если (SettingsCategory->GetSections(SettingsSections) > 0)
62     Объявляет — FToolMenuSection& Section = MenuBuilder->AddSection(SettingsCategory->GetName(), SettingsCategory->GetDisplayName());
64     Вызывает SettingsSections.Sort( [](const ISettingsSectionPtr& First, const ISettingsSectionPtr& Second) { return First->GetDisplayName().ToString() < Second->GetDisplayName().ToString(); })
70     Цикл — for (int32 SectionIndex = 0; SectionIndex < SettingsSections.Num(); ++SectionIndex)
72       Объявляет — ISettingsSectionPtr SettingsSection = SettingsSections[SectionIndex];
74       Вызывает Section.AddMenuEntry( SettingsSection->GetName(), SettingsSection->GetDisplayName(), SettingsSection->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&FSettingsMenu::OpenSettings, SettingsContainerName, SettingsCategory->GetName(), SettingsSection->GetName())) )
```

<a id="sym-1056366"></a>

## FSettingsMenu::MakeMenu::__anon4101e8b70102

Source/Editor/MainFrame/Private/Menus/SettingsMenu.h, строка 66 · function

```
FSettingsMenu::MakeMenu::__anon4101e8b70102(const ISettingsSectionPtr& First, const ISettingsSectionPtr& Second)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает First->GetDisplayName().ToString() < Second->GetDisplayName().ToString()
```

<a id="sym-1056367"></a>

## FSettingsMenu::OpenSettings

Source/Editor/MainFrame/Private/Menus/SettingsMenu.h, строка 93 · function

```
void FSettingsMenu::OpenSettings(FName ContainerName,FName CategoryName,FName SectionName)
```

AST · строки 93–96

```
95 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ContainerName, CategoryName, SectionName)
```

<a id="sym-1056368"></a>

## FMainFrameWindowOverrides::FMainFrameWindowOverrides

Source/Editor/MainFrame/Public/Interfaces/IEditorMainFrameProvider.h, строка 30 · function

```
FMainFrameWindowOverrides::FMainFrameWindowOverrides()
```

AST · строки 30–35

```
31 Инициализирует — : bEmbedTitleAreaContent(true) , bIsUserSizable(true) , bSupportsMaximize(true) , bSupportsMinimize(true)
35 Пустое тело функции.
```

<a id="sym-1056369"></a>

## IEditorMainFrameProvider::~IEditorMainFrameProvider

Source/Editor/MainFrame/Public/Interfaces/IEditorMainFrameProvider.h, строка 45 · prototype

```
IEditorMainFrameProvider::~IEditorMainFrameProvider()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1056370"></a>

## IEditorMainFrameProvider::GetModularFeatureName

Source/Editor/MainFrame/Public/Interfaces/IEditorMainFrameProvider.h, строка 47 · function

```
FName IEditorMainFrameProvider::GetModularFeatureName()
```

AST · строки 47–51

```
49 Объявляет — static FName FeatureName = FName(TEXT("EditorMainFrameProvider"));
50 Возвращает FeatureName
```

<a id="sym-1056371"></a>

## IEditorMainFrameProvider::IsRequestingMainFrameControl

Source/Editor/MainFrame/Public/Interfaces/IEditorMainFrameProvider.h, строка 59 · prototype

```
bool IEditorMainFrameProvider::IsRequestingMainFrameControl() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056372"></a>

## IEditorMainFrameProvider::GetDesiredWindowConfiguration

Source/Editor/MainFrame/Public/Interfaces/IEditorMainFrameProvider.h, строка 65 · prototype

```
FMainFrameWindowOverrides IEditorMainFrameProvider::GetDesiredWindowConfiguration() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056373"></a>

## IEditorMainFrameProvider::CreateMainFrameContentWidget

Source/Editor/MainFrame/Public/Interfaces/IEditorMainFrameProvider.h, строка 72 · prototype

```
TSharedRef<SWidget> IEditorMainFrameProvider::CreateMainFrameContentWidget() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056374"></a>

## IHomeScreenProvider::~IHomeScreenProvider

Source/Editor/MainFrame/Public/Interfaces/IHomeScreenProvider.h, строка 15 · function

```
IHomeScreenProvider::~IHomeScreenProvider()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1056375"></a>

## IHomeScreenProvider::GetModularFeatureName

Source/Editor/MainFrame/Public/Interfaces/IHomeScreenProvider.h, строка 17 · function

```
FName IHomeScreenProvider::GetModularFeatureName()
```

AST · строки 17–21

```
19 Объявляет — static FName FeatureName = FName(TEXT("HomeScreenProvider"));
20 Возвращает FeatureName
```

<a id="sym-1056376"></a>

## IHomeScreenProvider::IsRequestingHomeScreenPageControl

Source/Editor/MainFrame/Public/Interfaces/IHomeScreenProvider.h, строка 26 · prototype

```
bool IHomeScreenProvider::IsRequestingHomeScreenPageControl() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056377"></a>

## IHomeScreenProvider::GetHomeScreenPriority

Source/Editor/MainFrame/Public/Interfaces/IHomeScreenProvider.h, строка 34 · prototype

```
int32 IHomeScreenProvider::GetHomeScreenPriority()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056378"></a>

## IHomeScreenProvider::GetHomeScreenWidgetSettings

Source/Editor/MainFrame/Public/Interfaces/IHomeScreenProvider.h, строка 39 · prototype

```
FHomeScreenWidgetSettings IHomeScreenProvider::GetHomeScreenWidgetSettings() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056379"></a>

## IMainFrameModule::CreateHomeScreenWidget

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 49 · prototype

```
TSharedRef<SWidget> IMainFrameModule::CreateHomeScreenWidget(const TSharedPtr<SDockTab> & InParentTab,FHomeScreenWidgetSettings InSettings=FHomeScreenWidgetSettings ())
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056380"></a>

## IMainFrameModule::CreateDefaultMainFrame

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 57 · prototype

```
void IMainFrameModule::CreateDefaultMainFrame(const bool bStartImmersive,const bool bStartPIE)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056381"></a>

## IMainFrameModule::RecreateDefaultMainFrame

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 66 · prototype

```
void IMainFrameModule::RecreateDefaultMainFrame(const bool bStartImmersive,const bool bStartPIE)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056382"></a>

## IMainFrameModule::ReconstructDefaultMainFrameContent

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 74 · prototype

```
void IMainFrameModule::ReconstructDefaultMainFrameContent(const bool bStartImmersive,const bool bStartPIE)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056383"></a>

## IMainFrameModule::IsRecreatingDefaultMainFrame

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 79 · prototype

```
bool IMainFrameModule::IsRecreatingDefaultMainFrame() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056384"></a>

## IMainFrameModule::MakeMainMenu

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 91 · prototype

```
TSharedRef<SWidget> IMainFrameModule::MakeMainMenu(const TSharedPtr<FTabManager> & TabManager,const FName MenuName,FToolMenuContext & ToolMenuContext) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056385"></a>

## IMainFrameModule::MakeDeveloperTools

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 110 · prototype

```
TSharedRef<SWidget> IMainFrameModule::MakeDeveloperTools(const TArray<FMainFrameDeveloperTool> & AdditionalTools) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056386"></a>

## IMainFrameModule::IsWindowInitialized

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 117 · prototype

```
bool IMainFrameModule::IsWindowInitialized() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056387"></a>

## IMainFrameModule::GetParentWindow

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 124 · prototype

```
TSharedPtr<SWindow> IMainFrameModule::GetParentWindow() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056388"></a>

## IMainFrameModule::SetMainTab

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 131 · prototype

```
void IMainFrameModule::SetMainTab(const TSharedRef<SDockTab> & MainTab)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056389"></a>

## IMainFrameModule::EnableTabClosedDelegate

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 136 · prototype

```
void IMainFrameModule::EnableTabClosedDelegate()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056390"></a>

## IMainFrameModule::DisableTabClosedDelegate

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 141 · prototype

```
void IMainFrameModule::DisableTabClosedDelegate()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056391"></a>

## IMainFrameModule::RequestCloseEditor

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 147 · prototype

```
void IMainFrameModule::RequestCloseEditor()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056392"></a>

## IMainFrameModule::SetLevelNameForWindowTitle

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 154 · prototype

```
void IMainFrameModule::SetLevelNameForWindowTitle(const FString & InLevelFileName)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056393"></a>

## IMainFrameModule::SetApplicationTitleOverride

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 161 · prototype

```
void IMainFrameModule::SetApplicationTitleOverride(const FText & NewOverriddenApplicationTitle)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056394"></a>

## IMainFrameModule::GetLoadedLevelName

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 168 · prototype

```
FString IMainFrameModule::GetLoadedLevelName() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056395"></a>

## IMainFrameModule::GetMainFrameCommandBindings

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 170 · prototype

```
TSharedRef<FUICommandList> & IMainFrameModule::GetMainFrameCommandBindings()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056396"></a>

## IMainFrameModule::GetMRUFavoritesList

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 177 · prototype

```
class:FMainMRUFavoritesList * IMainFrameModule::GetMRUFavoritesList() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056397"></a>

## IMainFrameModule::GetApplicationTitle

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 186 · prototype

```
const FText IMainFrameModule::GetApplicationTitle(const bool bIncludeGameName) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056398"></a>

## IMainFrameModule::ShowAboutWindow

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 191 · prototype

```
void IMainFrameModule::ShowAboutWindow() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056399"></a>

## IMainFrameModule::DECLARE_EVENT_TwoParams

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 196 · prototype

```
IMainFrameModule::DECLARE_EVENT_TwoParams(IMainFrameModule,FMainFrameCreationFinishedEvent,TSharedPtr<SWindow>,bool)
```

Явное объявление · строки 196–196

```
Объявляет событие. Аргументы объявления — (IMainFrameModule,FMainFrameCreationFinishedEvent,TSharedPtr<SWindow>,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1056400"></a>

## IMainFrameModule::OnMainFrameCreationFinished

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 197 · prototype

```
FMainFrameCreationFinishedEvent & IMainFrameModule::OnMainFrameCreationFinished()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056401"></a>

## IMainFrameModule::DECLARE_EVENT_TwoParams

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 202 · prototype

```
IMainFrameModule::DECLARE_EVENT_TwoParams(IMainFrameModule,FMainFrameSDKNotInstalled,const FString &,const FString &)
```

Явное объявление · строки 202–202

```
Объявляет событие. Аргументы объявления — (IMainFrameModule,FMainFrameSDKNotInstalled,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1056402"></a>

## IMainFrameModule::OnMainFrameSDKNotInstalled

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 203 · prototype

```
FMainFrameSDKNotInstalled & IMainFrameModule::OnMainFrameSDKNotInstalled()
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056403"></a>

## IMainFrameModule::BroadcastMainFrameSDKNotInstalled

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 204 · prototype

```
void IMainFrameModule::BroadcastMainFrameSDKNotInstalled(const FString & PlatformName,const FString & DocLink)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056404"></a>

## IMainFrameModule::DECLARE_EVENT_TwoParams

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 209 · prototype

```
IMainFrameModule::DECLARE_EVENT_TwoParams(IMainFrameModule,FMainFrameRequestResource,const FString &,const FString &)
```

Явное объявление · строки 209–209

```
Объявляет событие. Аргументы объявления — (IMainFrameModule,FMainFrameRequestResource,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1056405"></a>

## IMainFrameModule::OnMainFrameRequestResource

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 210 · prototype

```
FMainFrameRequestResource & IMainFrameModule::OnMainFrameRequestResource()
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056406"></a>

## IMainFrameModule::BroadcastMainFrameRequestResource

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 211 · prototype

```
void IMainFrameModule::BroadcastMainFrameRequestResource(const FString & Category,const FString & ResourceName)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056407"></a>

## IMainFrameModule::EnableDelayedShowMainFrame

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 216 · prototype

```
void IMainFrameModule::EnableDelayedShowMainFrame()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056408"></a>

## IMainFrameModule::ShowDelayedMainFrame

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 221 · prototype

```
void IMainFrameModule::ShowDelayedMainFrame()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056409"></a>

## IMainFrameModule::DECLARE_DELEGATE_RetVal

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 226 · prototype

```
IMainFrameModule::DECLARE_DELEGATE_RetVal(bool,FMainFrameCanCloseEditor)
```

Явное объявление · строки 226–226

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FMainFrameCanCloseEditor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1056410"></a>

## IMainFrameModule::RegisterCanCloseEditor

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 231 · prototype

```
FDelegateHandle IMainFrameModule::RegisterCanCloseEditor(const FMainFrameCanCloseEditor & InDelegate)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056411"></a>

## IMainFrameModule::UnregisterCanCloseEditor

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 236 · prototype

```
void IMainFrameModule::UnregisterCanCloseEditor(FDelegateHandle InHandle)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056412"></a>

## IMainFrameModule::ExecuteCanCloseEditorDelegates

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 238 · prototype

```
bool IMainFrameModule::ExecuteCanCloseEditorDelegates()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056413"></a>

## IMainFrameModule::SetEditorSettingsDefaultSelectionOverride

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 244 · prototype

```
void IMainFrameModule::SetEditorSettingsDefaultSelectionOverride(FName CategoryName=FName (),FName SectionName=FName ())
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056414"></a>

## IMainFrameModule::GetEditorSettingsDefaultSelectionOverride

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 250 · prototype

```
void IMainFrameModule::GetEditorSettingsDefaultSelectionOverride(FName & OutCategoryName,FName & OutSectionName)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056415"></a>

## IMainFrameModule::ShowProjectBrowser

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 255 · prototype

```
void IMainFrameModule::ShowProjectBrowser(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056416"></a>

## IMainFrameModule::RegisterShowProjectBrowserOverride

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 260 · prototype

```
FDelegateHandle IMainFrameModule::RegisterShowProjectBrowserOverride(const FShowProjectBrowser & InShowProjectBrowserOverride)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056417"></a>

## IMainFrameModule::UnregisterShowProjectBrowserOverride

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 265 · prototype

```
void IMainFrameModule::UnregisterShowProjectBrowserOverride(FDelegateHandle InHandle)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056418"></a>

## IMainFrameModule::GetHomeScreenTabLabel

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 270 · function

```
FText & IMainFrameModule::GetHomeScreenTabLabel()
```

Границы Ctags · строки 270–274

```
272 Объявляет — static FText HomeScreenTabLabel = NSLOCTEXT("MainFrameModule", "HomePanelDisplayName", "Home Panel");
273 Возвращает HomeScreenTabLabel
```

<a id="sym-1056419"></a>

## IMainFrameModule::Get

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 284 · function

```
IMainFrameModule & IMainFrameModule::Get()
```

Границы Ctags · строки 284–288

```
286 Объявляет — static const FName MainFrameModuleName = "MainFrame";
287 Возвращает FModuleManager::LoadModuleChecked<IMainFrameModule>(MainFrameModuleName)
```

<a id="sym-1056420"></a>

## IMainFrameModule::~IMainFrameModule

Source/Editor/MainFrame/Public/Interfaces/IMainFrameModule.h, строка 295 · prototype

```
IMainFrameModule::~IMainFrameModule()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1056421"></a>

## FHomeScreenLoadAtStartupSetting::FHomeScreenLoadAtStartupSetting

Source/Editor/MainFrame/Public/Settings/HomeScreenCommon.h, строка 60 · prototype

```
FHomeScreenLoadAtStartupSetting::FHomeScreenLoadAtStartupSetting()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1056422"></a>

## FHomeScreenLoadAtStartupSetting::FHomeScreenLoadAtStartupSetting

Source/Editor/MainFrame/Public/Settings/HomeScreenCommon.h, строка 61 · function

```
FHomeScreenLoadAtStartupSetting::FHomeScreenLoadAtStartupSetting(FOnSetLoadAtStartup InOnSetLoadAtStartup,FOnGetLoadAtStartup InOnGetLoadAtStartup)
```

AST · строки 61–65

```
62 Инициализирует — : OnSetLoadAtStartupDelegate(InOnSetLoadAtStartup) , OnGetLoadAtStartupDelegate(InOnGetLoadAtStartup)
64 Пустое тело функции.
```

<a id="sym-1056423"></a>

## FHomeScreenLoadAtStartupSetting::OnLoadAtStartupChanged

Source/Editor/MainFrame/Public/Settings/HomeScreenCommon.h, строка 68 · function

```
FOnLoadAtStartupChanged & FHomeScreenLoadAtStartupSetting::OnLoadAtStartupChanged()
```

Границы Ctags · строки 68–68

```
68 Возвращает OnLoadAtStartupChangedDelegate
```

<a id="sym-1056424"></a>

## FHomeScreenLoadAtStartupSetting::SetOnLoadAtStartup

Source/Editor/MainFrame/Public/Settings/HomeScreenCommon.h, строка 69 · function

```
void FHomeScreenLoadAtStartupSetting::SetOnLoadAtStartup(bool InAutoLoadOption) const
```

Передаёт управление OnSetLoadAtStartupDelegate.ExecuteIfBound с аргументами InAutoLoadOption. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает OnSetLoadAtStartupDelegate.ExecuteIfBound(InAutoLoadOption)
```

<a id="sym-1056425"></a>

## FHomeScreenLoadAtStartupSetting::GetOnLoadAtStartup

Source/Editor/MainFrame/Public/Settings/HomeScreenCommon.h, строка 70 · function

```
bool FHomeScreenLoadAtStartupSetting::GetOnLoadAtStartup() const
```

AST · строки 70–70

```
70 Возвращает OnGetLoadAtStartupDelegate.IsBound() ? OnGetLoadAtStartupDelegate.Execute() : false
```

<a id="sym-1056426"></a>

## FHomeScreenWidgetSettings::FHomeScreenWidgetSettings

Source/Editor/MainFrame/Public/Settings/HomeScreenCommon.h, строка 83 · function

```
FHomeScreenWidgetSettings::FHomeScreenWidgetSettings()
```

AST · строки 83–89

```
84 Инициализирует — : bAlwaysShowRecentList(false) , RecentProjectListWidget(SNullWidget::NullWidget) , UnrealLogoBrush(nullptr) , OnGetStartupSetting()
88 Пустое тело функции.
```

<a id="sym-1056427"></a>

## UHomeScreenSettings::UHomeScreenSettings

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 16 · prototype

```
UHomeScreenSettings::UHomeScreenSettings()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055976)

<a id="sym-1056428"></a>

## UHomeScreenSettings::PostEditChangeProperty

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 23 · prototype

```
void UHomeScreenSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055977)

<a id="sym-1056429"></a>

## UHomeScreenSettings::PostInitProperties

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 24 · prototype

```
void UHomeScreenSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055978)

<a id="sym-1056430"></a>

## UHomeScreenSettings::OnLoadAtStartupChanged

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 27 · function

```
FOnLoadAtStartupChanged & UHomeScreenSettings::OnLoadAtStartupChanged()
```

Границы Ctags · строки 27–27

```
27 Возвращает OnLoadAtStartupChangedDelegate
```

<a id="sym-1056431"></a>

## UHomeScreenSettings::GetLoadAtStartupSetting

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 29 · prototype

```
FHomeScreenLoadAtStartupSetting & UHomeScreenSettings::GetLoadAtStartupSetting()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055979)

<a id="sym-1056432"></a>

## UHomeScreenSettings::OnMostRecentProjectEditorSettingChanged

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 32 · prototype

```
void UHomeScreenSettings::OnMostRecentProjectEditorSettingChanged(bool bInAutoLoad)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055980)

<a id="sym-1056433"></a>

## UHomeScreenSettings::SetLoadAtStartupChanged

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 33 · prototype

```
void UHomeScreenSettings::SetLoadAtStartupChanged(bool bInAutoLoad)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055981)

<a id="sym-1056434"></a>

## UHomeScreenSettings::GetLoadAtStartupChanged

Source/Editor/MainFrame/Public/Settings/HomeScreenSettings.h, строка 34 · prototype

```
bool UHomeScreenSettings::GetLoadAtStartupChanged() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055982)

<a id="sym-1056435"></a>

## UE::Mass::Debugger::Private::BitSetDistance

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 32 · function

```
int32 UE::Mass::Debugger::Private::BitSetDistance(const TBitSet & A,const TBitSet & B)
```

AST · строки 32–35

```
34 Возвращает (A - B).CountStoredTypes() + (B - A).CountStoredTypes()
```

<a id="sym-1056436"></a>

## UE::Mass::Debugger::Private::CalcArchetypeBitDistance

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 37 · function

```
float UE::Mass::Debugger::Private::CalcArchetypeBitDistance(FMassDebuggerArchetypeData & A,FMassDebuggerArchetypeData & B)
```

AST · строки 37–45

```
39 Объявляет — int32 TotalLength = A.Composition.CountStoredTypes() + B.Composition.CountStoredTypes();
41 Вызывает check(TotalLength > 0)
43 Возвращает float(BitSetDistance(A.Composition.GetElementsBitSet(), B.Composition.GetElementsBitSet())) / TotalLength
```

<a id="sym-1056437"></a>

## UE::Mass::Debugger::Private::MakeDisplayName

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 47 · function

```
void UE::Mass::Debugger::Private::MakeDisplayName(const FString & InName,FString & OutDisplayName)
```

AST · строки 47–60

```
49 Записывает в OutDisplayName значение InName
51 Объявляет — const UMassDebuggerSettings* DebuggerSettings = GetDefault<UMassDebuggerSettings>();
52 Вызывает check(DebuggerSettings)
53 Если (DebuggerSettings->bStripMassPrefix == false)
55   Завершает вызов без значения
58 Вызывает OutDisplayName.RemoveFromStart(TEXT("Default__"), ESearchCase::CaseSensitive)
59 Вызывает OutDisplayName.RemoveFromStart(TEXT("Mass"), ESearchCase::CaseSensitive)
```

<a id="sym-1056438"></a>

## UE::Mass::Debugger::Private::CalcProcessorHash

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 62 · function

```
uint32 UE::Mass::Debugger::Private::CalcProcessorHash(const UMassProcessor & Processor)
```

Возвращает результат PointerHash с аргументами &Processor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает PointerHash(&Processor)
```

<a id="sym-1056439"></a>

## UE::Mass::Debugger::Private::IsDebuggableProcessor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 69 · function

```
bool UE::Mass::Debugger::Private::IsDebuggableProcessor(const UWorld * ContextWorld,const UMassProcessor & Processor)
```

AST · строки 69–77

```
71 Возвращает IsValid(&Processor) && Processor.HasAnyFlags(RF_ClassDefaultObject) == false && Processor.GetWorld() == ContextWorld // checking ContextWorld is a cheaper way of supporting the declared behavior, since if there is a world then // the processors are definitely not CDO owned (by design). Is there is no world we need to check specifically. && (ContextWorld != nullptr || Processor.GetOuter()->HasAnyFlags(RF_ClassDefaultObject) == false)
```

<a id="sym-1056440"></a>

## FMassDebuggerEnvironment::GetDisplayName

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 83 · function

```
FString FMassDebuggerEnvironment::GetDisplayName() const
```

AST · строки 83–101

```
85 Объявляет — FString DisplayName;
87 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
88   Если (TSharedPtr<const FMassEntityManager> EntityManagerPtr = GetEntityManager())
90     Обновляет DisplayName операцией += с EntityManagerPtr->DebugGetName()
91     Если (DisplayName.Len())
93       Обновляет DisplayName операцией += с TEXT(" - ")
98 Объявляет — const UWorld* WorldPtr = World.Get();
99 Обновляет DisplayName операцией += с WorldPtr ? WorldPtr->GetDebugDisplayName() : TEXT("No World")
100 Возвращает DisplayName
```

<a id="sym-1056441"></a>

## FMassDebuggerEnvironment::GetEntityManager

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 103 · function

```
TSharedPtr<const FMassEntityManager> FMassDebuggerEnvironment::GetEntityManager() const
```

Возвращает результат EntityManager.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает EntityManager.Pin()
```

<a id="sym-1056442"></a>

## FMassDebuggerEnvironment::GetMutableEntityManager

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 108 · function

```
TSharedPtr<FMassEntityManager> FMassDebuggerEnvironment::GetMutableEntityManager() const
```

AST · строки 108–121

```
110 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
111   Если (TSharedPtr<const FMassEntityManager> SharedConstEntityManager = GetEntityManager())
113     Объявляет — FMassDebugger::FEnvironment* Environment = FMassDebugger::FindEnvironmentForEntityManager(*SharedConstEntityManager);
114     Если (Environment)
116       Возвращает Environment->MutableEntityManager.Pin()
120 Возвращает nullptr
```

<a id="sym-1056443"></a>

## FMassDebuggerQueryData::FMassDebuggerQueryData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 126 · function

```
FMassDebuggerQueryData::FMassDebuggerQueryData(const FMassEntityQuery & Query,const FText & InLabel)
```

AST · строки 126–133

```
127 Инициализирует — : Label(InLabel)
129 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
130   Вызывает FMassDebugger::GetQueryExecutionRequirements(Query, ExecutionRequirements)
131   Записывает в SourceQuery значение Query
```

<a id="sym-1056444"></a>

## FMassDebuggerQueryData::FMassDebuggerQueryData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 135 · function

```
FMassDebuggerQueryData::FMassDebuggerQueryData(const FMassSubsystemRequirements & SubsystemRequirements,const FText & InLabel)
```

AST · строки 135–141

```
136 Инициализирует — : Label(InLabel)
138 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
139   Вызывает SubsystemRequirements.ExportRequirements(ExecutionRequirements)
```

<a id="sym-1056445"></a>

## FMassDebuggerQueryData::GetTotalBitsUsedCount

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 143 · function

```
int32 FMassDebuggerQueryData::GetTotalBitsUsedCount()
```

Возвращает результат ExecutionRequirements.GetTotalBitsUsedCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает ExecutionRequirements.GetTotalBitsUsedCount()
```

<a id="sym-1056446"></a>

## FMassDebuggerQueryData::IsEmpty

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 148 · function

```
bool FMassDebuggerQueryData::IsEmpty() const
```

Возвращает результат ExecutionRequirements.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает ExecutionRequirements.IsEmpty()
```

<a id="sym-1056447"></a>

## FMassDebuggerProcessorData::FMassDebuggerProcessorData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 156 · function

```
FMassDebuggerProcessorData::FMassDebuggerProcessorData(const UMassProcessor & InProcessor)
```

AST · строки 156–171

```
158 Вызывает SetProcessor(InProcessor)
159 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
160   Объявляет — TConstArrayView<FMassEntityQuery*> ProcessorQueries = FMassDebugger::GetProcessorQueries(InProcessor);
162   Записывает в ProcessorRequirements значение MakeShareable(new FMassDebuggerQueryData(InProcessor.GetProcessorRequirements(), LOCTEXT("MassProcessorRequirementsLabel", "Processor Requirements")))
164   Вызывает Queries.Reserve(ProcessorQueries.Num())
165   Перебор — for (const FMassEntityQuery* Query : ProcessorQueries)
167     Вызывает check(Query)
168     Вызывает Queries.Add(MakeShareable(new FMassDebuggerQueryData(*Query, LOCTEXT("MassEntityQueryLabel", "Query"))))
```

<a id="sym-1056448"></a>

## FMassDebuggerProcessorData::FMassDebuggerProcessorData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 173 · function

```
FMassDebuggerProcessorData::FMassDebuggerProcessorData(const FMassEntityManager & InEntityManager,const UMassProcessor & InProcessor,const TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & InTransientArchetypesMap)
```

AST · строки 173–226

```
176 Вызывает SetProcessor(InProcessor)
177 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
178   Записывает в EntityManager значение InEntityManager.AsWeak()
181   Объявляет — UMassProcessor& MutableProcessor = const_cast<UMassProcessor&>(InProcessor);
182   Объявляет — TConstArrayView<FMassEntityQuery*> ProcessorQueries = FMassDebugger::GetUpToDateProcessorQueries(InEntityManager, MutableProcessor);
184   Записывает в ProcessorRequirements значение MakeShareable(new FMassDebuggerQueryData(InProcessor.GetProcessorRequirements(), LOCTEXT("MassProcessorRequirementsLabel", "Processor Requirements")))
186   Объявляет — const FMassEntityHandle SelectedEntityHandle = UE::Mass::Debug::bTestSelectedEntityAgainstProcessorQueries ? FMassDebugger::GetSelectedEntity(InEntityManager) : FMassEntityHandle();
189   Объявляет — FStringOutputDevice SelectedEntityFailureJustificationLog;
190   Вызывает SelectedEntityFailureJustificationLog.SetAutoEmitLineTerminator(true)
191   Объявляет — const FText SelectedEntityHandleDescription = UE::Mass::Debug::bTestSelectedEntityAgainstProcessorQueries ? FText::Format(LOCTEXT("WhyNotEntityJustificationLabel", "Why not entity {0}:"), FText::FromString(SelectedEntityHandle.DebugGetDescription())) : FText();
195   Вызывает Queries.Reserve(ProcessorQueries.Num())
196   Перебор — for (const FMassEntityQuery* Query : ProcessorQueries)
198     Вызывает check(Query)
199     Объявляет — TSharedPtr<FMassDebuggerQueryData>& QueryData = Queries.Add_GetRef(MakeShareable(new FMassDebuggerQueryData(*Query, LOCTEXT("MassEntityQueryLabel", "Query"))));
201     Если (SelectedEntityHandle.IsValid())
203       Объявляет — const FMassArchetypeHandle ArchetypeHandle = InEntityManager.GetArchetypeForEntity(SelectedEntityHandle);
204       Если (ArchetypeHandle.IsValid() && Query->GetArchetypes().Contains(ArchetypeHandle) == false)
206         Если (FMassArchetypeHelper::DoesArchetypeMatchRequirements(FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle), *Query , false, &SelectedEntityFailureJustificationLog) == false)
209           Объявляет — FTextBuilder DescriptionBuilder;
210           Вызывает DescriptionBuilder.AppendLine(QueryData->AdditionalInformation)
211           Вызывает DescriptionBuilder.AppendLine(SelectedEntityHandleDescription)
212           Вызывает DescriptionBuilder.AppendLine(SelectedEntityFailureJustificationLog)
213           Записывает в QueryData->AdditionalInformation значение DescriptionBuilder.ToText()
215           Вызывает SelectedEntityFailureJustificationLog.Reset()
220     Перебор — for (const FMassArchetypeHandle& ArchetypeHandle : Query->GetArchetypes())
222       Вызывает ValidArchetypes.Add(InTransientArchetypesMap.FindChecked(ArchetypeHandle))
```

<a id="sym-1056449"></a>

## FMassDebuggerProcessorData::SetProcessor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 228 · function

```
void FMassDebuggerProcessorData::SetProcessor(const UMassProcessor & InProcessor)
```

AST · строки 228–249

```
230 Записывает в Name значение InProcessor.GetProcessorName()
231 Вызывает UE::Mass::Debugger::Private::MakeDisplayName(Name, Label)
233 Записывает в Processor значение &InProcessor
234 Записывает в ProcessorHash значение UE::Mass::Debugger::Private::CalcProcessorHash(InProcessor)
235 Записывает в bIsActive значение InProcessor.IsActive()
236 Если (bIsActive == false)
238   Вызывает Label.InsertAt(0, TEXT("[INACTIVE] "))
241 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
242   Объявляет — FStringOutputDevice DescriptionDevice;
243   Вызывает InProcessor.DebugOutputDescription(DescriptionDevice)
244   Если (DescriptionDevice != InProcessor.GetProcessorName())
246     Записывает в Description значение MoveTemp(DescriptionDevice)
```

<a id="sym-1056450"></a>

## FMassDebuggerArchetypeData::FMassDebuggerArchetypeData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 254 · function

```
FMassDebuggerArchetypeData::FMassDebuggerArchetypeData(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 254–337

```
256 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
257   Записывает в Handle значение ArchetypeHandle
258   Записывает в Composition значение FMassDebugger::GetArchetypeComposition(ArchetypeHandle)
259   Записывает в SparseElementsBitset значение FMassDebugger::GetArchetypeSparseElementsBitset(ArchetypeHandle)
262   Записывает в CompositionHash значение Composition.CalculateHash()
263   Записывает в FullHash значение CompositionHash
265   Объявляет — FString FullHashAsString;
266   Вызывает BytesToHexLower(reinterpret_cast<const uint8*>(&FullHash), sizeof(FullHash), FullHashAsString)
267   Записывает в HashLabel значение FText::FromString(FullHashAsString)
269   Вызывает FMassDebugger::GetArchetypeEntityStats(ArchetypeHandle, ArchetypeStats)
271   Объявляет — const TConstArrayView<FName> DebugNames = FMassDebugger::GetArchetypeDebugNames(ArchetypeHandle);
273   Если (DebugNames.IsEmpty())
276     Объявляет — FString HashAsString;
277     Вызывает BytesToHexLower(reinterpret_cast<const uint8*>(&CompositionHash), sizeof(CompositionHash), HashAsString)
278     Записывает в PrimaryDebugName значение HashAsString
281     Если (FMassFragmentBitSet::FIndexIterator It = Composition.DebugGetFragments().GetIndexIterator())
283       Объявляет — const FName FirstStructName = Composition.DebugGetFragments().DebugGetStructTypeName(*It);
284       Объявляет — TStringBuilder<256> StringBuilder;
285       Вызывает StringBuilder.Append(FirstStructName.ToString())
286       Вызывает StringBuilder.Append(TEXT("..."))
287       Записывает в Label значение FText::FromString(StringBuilder.ToString())
289     Иначе
291       Записывает в Label значение FText::FromString(HashAsString)
294     Записывает в LabelLong значение Label
296   Иначе
298     Записывает в PrimaryDebugName значение DebugNames[0].ToString()
300     Объявляет — TStringBuilder<256> StringBuilder;
303     Вызывает StringBuilder.Reset()
304     Вызывает StringBuilder.Append(DebugNames[0].ToString())
305     Если (DebugNames.Num() > 1)
307       Вызывает StringBuilder.Append(TEXT("..."))
309     Записывает в Label значение FText::FromString(StringBuilder.ToString())
312     Вызывает StringBuilder.Reset()
313     Цикл — for (int i = 0; i < DebugNames.Num(); i++)
315       Если (i > 0)
317         Вызывает StringBuilder.Append(TEXT(", "))
319       Вызывает StringBuilder.Append(DebugNames[i].ToString())
321     Записывает в LabelLong значение FText::FromString(StringBuilder.ToString())
324     Вызывает StringBuilder.Reset()
325     Цикл — for (int i = 0; i < DebugNames.Num(); i++)
327       Если (i > 0)
329         Вызывает StringBuilder.Append(TEXT("\n"))
331       Вызывает StringBuilder.Append(DebugNames[i].ToString())
333     Записывает в LabelTooltip значение FText::FromString(StringBuilder.ToString())
```

<a id="sym-1056451"></a>

## FMassDebuggerArchetypeData::GetTotalBitsUsedCount

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 339 · function

```
int32 FMassDebuggerArchetypeData::GetTotalBitsUsedCount() const
```

Возвращает результат Composition.CountStoredTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает Composition.CountStoredTypes()
```

<a id="sym-1056452"></a>

## FMassDebuggerFragmentData::FMassDebuggerFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 347 · function

```
FMassDebuggerFragmentData::FMassDebuggerFragmentData(TNotNull<const UScriptStruct * > InFragment)
```

AST · строки 347–358

```
348 Инициализирует — : Fragment(InFragment)
350 Если (Fragment.IsValid())
352   Записывает в Name значение Fragment.Pin()->GetDisplayNameText()
354 Иначе
356   Записывает в Name значение LOCTEXT("Invalid", "Invalid")
```

<a id="sym-1056453"></a>

## FMassDebuggerProcessingGraphNode::FMassDebuggerProcessingGraphNode

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 363 · function

```
FMassDebuggerProcessingGraphNode::FMassDebuggerProcessingGraphNode(const TSharedPtr<FMassDebuggerProcessorData> & InProcessorData,const UMassCompositeProcessor::FDependencyNode & InProcessorNode)
```

AST · строки 363–372

```
364 Инициализирует — : ProcessorData(InProcessorData)
366 Если (InProcessorNode.Processor == nullptr)
368   Завершает вызов без значения
371 Записывает в WaitForNodes значение InProcessorNode.Dependencies
```

<a id="sym-1056454"></a>

## FMassDebuggerProcessingGraphNode::GetLabel

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 374 · function

```
FText FMassDebuggerProcessingGraphNode::GetLabel() const
```

AST · строки 374–382

```
376 Если (ProcessorData.IsValid())
378   Возвращает FText::FromString(ProcessorData->Label)
381 Возвращает LOCTEXT("Invalid", "Invalid")
```

<a id="sym-1056455"></a>

## FMassDebuggerProcessingGraph::FMassDebuggerProcessingGraph

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 387 · function

```
FMassDebuggerProcessingGraph::FMassDebuggerProcessingGraph(const FMassDebuggerModel & DebuggerModel,TNotNull<const UMassCompositeProcessor * > InGraphOwner)
```

AST · строки 387–421

```
389 Записывает в Label значение InGraphOwner->GetProcessorName()
390 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
391   Объявляет — TConstArrayView<UMassCompositeProcessor::FDependencyNode> ProcessingGraph = FMassDebugger::GetProcessingGraph(*InGraphOwner);
393   Если (ProcessingGraph.Num() > 0)
395     Вызывает GraphNodes.Reserve(ProcessingGraph.Num())
396     Перебор — for (const UMassCompositeProcessor::FDependencyNode& Node : ProcessingGraph)
398       Вызывает check(Node.Processor)
399       Объявляет — const TSharedPtr<FMassDebuggerProcessorData>& ProcessorData = DebuggerModel.GetProcessorDataChecked(*Node.Processor);
400       Вызывает check(ProcessorData.IsValid())
401       Вызывает GraphNodes.Add(FMassDebuggerProcessingGraphNode(ProcessorData, Node))
406   Иначе
406     Если (InGraphOwner->IsEmpty() == false)
408       Объявляет — TConstArrayView<TObjectPtr<UMassProcessor>> HostedProcessors = FMassDebugger::GetHostedProcessors(*InGraphOwner);
409       Перебор — for (const TObjectPtr<UMassProcessor>& Processor : HostedProcessors)
411         Вызывает check(Processor)
412         Объявляет — const TSharedPtr<FMassDebuggerProcessorData>& ProcessorData = DebuggerModel.GetProcessorDataChecked(*Processor);
413         Вызывает check(ProcessorData.IsValid())
414         Вызывает GraphNodes.Add(FMassDebuggerProcessingGraphNode(ProcessorData))
418       Записывает в bSingleTheadGraph значение true
```

<a id="sym-1056456"></a>

## FMassDebuggerEnvironment::FMassDebuggerEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 426 · function

```
FMassDebuggerEnvironment::FMassDebuggerEnvironment(const TSharedRef<const FMassEntityManager> & InEntityManager)
```

AST · строки 426–430

```
427 Инициализирует — : EntityManager(InEntityManager), World(InEntityManager->GetWorld()), bNeedsValidWorld(InEntityManager->GetWorld() != nullptr)
428 Пустое тело функции.
```

<a id="sym-1056457"></a>

## FMassDebuggerModel::FMassDebuggerModel

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 435 · function

```
FMassDebuggerModel::FMassDebuggerModel()
```

AST · строки 435–443

```
437 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
438   Записывает в OnEntitySelectedHandle значение FMassDebugger::OnEntitySelectedDelegate.AddRaw(this, &FMassDebuggerModel::OnEntitySelected)
439   Записывает в OnBreakpointsChangedHandle значение FMassDebugger::OnBreakpointsChangedDelegate.AddRaw(this, &FMassDebuggerModel::OnBreakpointsChanged)
440   Вызывает LoadQueriesFromDisk()
441   Вызывает LoadBreakpointsFromDisk()
```

<a id="sym-1056458"></a>

## FMassDebuggerModel::~FMassDebuggerModel

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 447 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMassDebuggerModel::~FMassDebuggerModel()
```

AST · строки 447–455

```
449 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
450   Если (OnEntitySelectedHandle.IsValid())
452     Вызывает FMassDebugger::OnEntitySelectedDelegate.Remove(OnEntitySelectedHandle)
```

<a id="sym-1056459"></a>

## FMassDebuggerModel::SetEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 458 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMassDebuggerModel::SetEnvironment(const TSharedPtr<FMassDebuggerEnvironment> & Item)
```

AST · строки 458–474

```
460 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
461   Если (Item)
463     Записывает в Environment значение Item
464     Записывает в EnvironmentDisplayName значение Item->GetDisplayName()
466   Иначе
468     Записывает в Environment значение nullptr
469     Вызывает EnvironmentDisplayName.Reset()
472   Вызывает RefreshAll()
```

<a id="sym-1056460"></a>

## FMassDebuggerModel::RefreshAll

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 476 · function

```
void FMassDebuggerModel::RefreshAll()
```

AST · строки 476–497

```
478 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
479   Если (Environment)
481     Объявляет — TMap<FMassArchetypeHandle, TSharedPtr<FMassDebuggerArchetypeData>> TransientArchetypesMap;
483     Вызывает CacheArchetypesData(TransientArchetypesMap)
484     Объявляет — TArray<TNotNull<const UMassCompositeProcessor*>> CompositeProcessors;
485     Вызывает CacheProcessorsData(TransientArchetypesMap, CompositeProcessors)
486     Вызывает CacheProcessingGraphs(CompositeProcessors)
487     Вызывает CacheFragmentData()
488     Вызывает CacheTagData()
489     Вызывает ClearArchetypeSelection()
491     Вызывает ReconcileAllBreakpoints()
492     Вызывает ApplyBreakpointsToCurrentEnvironment()
494     Вызывает OnRefreshDelegate.Broadcast()
```

<a id="sym-1056461"></a>

## FMassDebuggerModel::SelectProcessor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 499 · function

```
void FMassDebuggerModel::SelectProcessor(TSharedPtr<FMassDebuggerProcessorData> & Processor)
```

AST · строки 499–502

```
501 Вызывает SelectProcessors(MakeArrayView(&Processor, 1), ESelectInfo::Direct)
```

<a id="sym-1056462"></a>

## FMassDebuggerModel::SelectProcessors

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 504 · function

```
void FMassDebuggerModel::SelectProcessors(TArrayView<TSharedPtr<FMassDebuggerProcessorData>> Processors,ESelectInfo::Type SelectInfo)
```

AST · строки 504–526

```
506 Записывает в SelectionMode значение EMassDebuggerSelectionMode::Processor
508 Вызывает ResetSelectedProcessors()
509 Вызывает ResetSelectedArchetypes()
511 Записывает в SelectedProcessors значение Processors
513 Перебор — for (TSharedPtr<FMassDebuggerProcessorData>& ProcessorData : SelectedProcessors)
515   Вызывает check(ProcessorData.IsValid())
516   Записывает в ProcessorData->Selection значение EMassDebuggerProcessorSelection::Selected
518   Перебор — for (TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : ProcessorData->ValidArchetypes)
520     Вызывает SelectedArchetypes.AddUnique(ArchetypeData)
521     Записывает в ArchetypeData->bIsSelected значение true
525 Вызывает OnProcessorsSelectedDelegate.Broadcast(SelectedProcessors, SelectInfo)
```

<a id="sym-1056463"></a>

## FMassDebuggerModel::ClearProcessorSelection

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 528 · function

```
void FMassDebuggerModel::ClearProcessorSelection()
```

AST · строки 528–535

```
530 Записывает в SelectionMode значение EMassDebuggerSelectionMode::None
532 Вызывает ResetSelectedProcessors()
534 Вызывает OnProcessorsSelectedDelegate.Broadcast(SelectedProcessors, ESelectInfo::Direct)
```

<a id="sym-1056464"></a>

## FMassDebuggerModel::SelectArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 537 · function

```
void FMassDebuggerModel::SelectArchetypes(TArrayView<TSharedPtr<FMassDebuggerArchetypeData>> InSelectedArchetypes,ESelectInfo::Type SelectInfo)
```

AST · строки 537–561

```
539 Вызывает ResetSelectedProcessors()
540 Вызывает ResetSelectedArchetypes()
542 Записывает в SelectionMode значение EMassDebuggerSelectionMode::Archetype
544 Записывает в SelectedArchetypes значение InSelectedArchetypes
546 Перебор — for (TSharedPtr<FMassDebuggerProcessorData>& ProcessorData : AllCachedProcessors)
548   Вызывает check(ProcessorData.IsValid())
549   Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : InSelectedArchetypes)
551     Если (ProcessorData->ValidArchetypes.Find(ArchetypeData) != INDEX_NONE)
553       Записывает в ProcessorData->Selection значение EMassDebuggerProcessorSelection::Selected
554       Вызывает SelectedProcessors.Add(ProcessorData)
555       Выходит из ближайшего цикла или switch — break;
560 Вызывает OnArchetypesSelectedDelegate.Broadcast(SelectedArchetypes, SelectInfo)
```

<a id="sym-1056465"></a>

## FMassDebuggerModel::ClearArchetypeSelection

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 563 · function

```
void FMassDebuggerModel::ClearArchetypeSelection()
```

AST · строки 563–569

```
565 Записывает в SelectionMode значение EMassDebuggerSelectionMode::None
567 Вызывает ResetSelectedArchetypes()
568 Вызывает OnArchetypesSelectedDelegate.Broadcast(SelectedArchetypes, ESelectInfo::Direct)
```

<a id="sym-1056466"></a>

## FMassDebuggerModel::CacheProcessorsData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 571 · function

```
void FMassDebuggerModel::CacheProcessorsData(const TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & InTransientArchetypesMap,TArray<TNotNull<const UMassCompositeProcessor * >> & OutCompositeProcessors)
```

AST · строки 571–656

```
573 Объявляет — static auto SortPredicate = [](const TSharedPtr<FMassDebuggerProcessorData>& A, const TSharedPtr<FMassDebuggerProcessorData>& B) { return A->Label < B->Label; };
578 Вызывает CachedProcessorCollections.Reset()
579 Вызывает AllCachedProcessors.Reset()
580 Вызывает ProcessorNames.Reset()
581 Вызывает ProcessorMap.Reset()
583 Если (Environment == nullptr)
585   Завершает вызов без значения
588 Объявляет — UWorld* World = Environment->World.Get();
590 Если (TSharedPtr<const FMassEntityManager> EntityManager = Environment->GetEntityManager())
593   Объявляет — TArray<const UMassProcessor*> TmpProcessors;
594   Перебор — for (auto& Providers : Environment->ProcessorProviders)
599     Вызывает Providers.Value(TmpProcessors)
600     Если (TmpProcessors.IsEmpty())
602       Переходит к следующей итерации — continue;
605     Объявляет — TSharedPtr<FProcessorCollection>& Collection = CachedProcessorCollections.Add_GetRef(MakeShareable(new FProcessorCollection(Providers.Key)));
606     Объявляет — TArray<TSharedPtr<FMassDebuggerProcessorData>>& Container = Collection->Container;
607     Вызывает Container.Reserve(TmpProcessors.Num())
608     Перебор — for (const UMassProcessor* Processor : TmpProcessors)
610       Если (Processor)
612         Если (const UMassCompositeProcessor* CompositeProcessor = Cast<const UMassCompositeProcessor>(Processor))
617           Вызывает OutCompositeProcessors.Emplace(CompositeProcessor)
619         Иначе
621           Вызывает AllCachedProcessors.Add( Container.Add_GetRef(MakeShareable(new FMassDebuggerProcessorData(*EntityManager, *Processor, InTransientArchetypesMap))) )
627     Вызывает Container.Sort(SortPredicate)
629     Вызывает TmpProcessors.Reset()
632 Иначе
634   Объявляет — TSharedPtr<FProcessorCollection>& Collection = CachedProcessorCollections.Add_GetRef(MakeShareable(new FProcessorCollection(TEXT("Global view"))));
635   Объявляет — TArray<TSharedPtr<FMassDebuggerProcessorData>>& Container = Collection->Container;
636   Цикл — for (FThreadSafeObjectIterator It(UMassProcessor::StaticClass()); It; ++It)
638     Объявляет — UMassProcessor* Processor = Cast<UMassProcessor>(*It);
639     Если (Processor && Cast<UMassCompositeProcessor>(Processor) == nullptr && UE::Mass::Debugger::Private::IsDebuggableProcessor(World, *Processor))
643       Вызывает Container.Add(MakeShareable(new FMassDebuggerProcessorData(*Processor)))
646   Вызывает Container.Sort(SortPredicate)
649 Вызывает AllCachedProcessors.Sort(SortPredicate)
651 Перебор — for (TSharedPtr<FMassDebuggerProcessorData>& Processor : AllCachedProcessors)
653   Вызывает ProcessorNames.Add(MakeShared<FString>(Processor->Name))
654   Вызывает ProcessorMap.Add(Processor->Name, Processor)
```

<a id="sym-1056467"></a>

## FMassDebuggerModel::CacheProcessorsData::__anon4bc593050102

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 574 · function

```
FMassDebuggerModel::CacheProcessorsData::__anon4bc593050102(const TSharedPtr<FMassDebuggerProcessorData>& A, const TSharedPtr<FMassDebuggerProcessorData>& B)
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — []
575 Возвращает A->Label < B->Label
```

<a id="sym-1056468"></a>

## FMassDebuggerModel::CacheProcessingGraphs

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 658 · function

```
void FMassDebuggerModel::CacheProcessingGraphs(TConstArrayView<TNotNull<const UMassCompositeProcessor * >> InCompositeProcessors)
```

AST · строки 658–666

```
660 Вызывает CachedProcessingGraphs.Reset()
662 Перебор — for (TNotNull<const UMassCompositeProcessor*> Processor : InCompositeProcessors)
664   Вызывает CachedProcessingGraphs.Add(MakeShareable(new FMassDebuggerProcessingGraph(*this, Processor)))
```

<a id="sym-1056469"></a>

## FMassDebuggerModel::CacheFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 668 · function

```
void FMassDebuggerModel::CacheFragmentData(TArray<TSharedPtr<FMassDebuggerFragmentData>> & OutData,const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> & FragmentTypes,bool bAppend)
```

AST · строки 668–734

```
674 Если (!bAppend)
676   Вызывает OutData.Reset()
679 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
680   Объявляет — TMap<const UScriptStruct*, TSharedPtr<FMassDebuggerFragmentData>> TempFragmentDataMap;
682   Перебор — for (const TWeakObjectPtr<const UScriptStruct>& WeakStruct : FragmentTypes)
684     Если (WeakStruct.IsValid())
686       Вызывает TempFragmentDataMap.Add(WeakStruct.Get(), MakeShared<FMassDebuggerFragmentData>(WeakStruct.Get()))
690   Если (IsCurrentEnvironmentValid())
692     Объявляет — const FMassEntityManager& EntityManager = *Environment->GetEntityManager();
693     Вызывает EntityManager.ForEachArchetype(0, TNumericLimits<int32>::Max(), [this, &TempFragmentDataMap](const FMassEntityManager& EntityManager, const FMassArchetypeHandle& ArchetypeHandle) { const int32 NumEntitiesInArchetype = EntityManager.DebugGetArchetypeEntitiesCount(ArchetypeHandle); EntityManager.ForEachArchetypeFragmentType(ArchetypeHandle, [this, &TempFragmentDataMap, &ArchetypeHandle, NumEntitiesInArchetype](const UScriptStruct* FragmentStruct) { if (FragmentStruct) { TSharedPtr<FMassDebuggerFragmentData>* FragmentEntry = TempFragmentDataMap.Find(FragmentStruct); if (FragmentEntry && (*FragmentEntry)) { (*FragmentEntry)->Archetypes.AddUnique(ArchetypeHandle); (*FragmentEntry)->NumEntities += NumEntitiesInArchetype; } } }); })
713   Вызывает OutData.Reserve(TempFragmentDataMap.Num())
714   Перебор — for (auto const& [FragmentStruct, FragmentData] : TempFragmentDataMap)
716     Вызывает OutData.Add(FragmentData)
719   Если (IsCurrentEnvironmentValid())
721     Объявляет — TWeakPtr<const FMassEntityManager> EntityManager = Environment->GetEntityManager().ToWeakPtr();
722     Перебор — for (TSharedPtr<FMassDebuggerFragmentData>& FragmentData : OutData)
724       Записывает в FragmentData->EntityManager значение EntityManager
728   Объявляет — static auto SortPredicate = [](const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B) { return A->Name.CompareTo(B->Name) <= 0; };
732   Вызывает OutData.Sort(SortPredicate)
```

<a id="sym-1056470"></a>

## FMassDebuggerModel::CacheFragmentData::__anon4bc593050202

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 694 · function

```
FMassDebuggerModel::CacheFragmentData::__anon4bc593050202(const FMassEntityManager& EntityManager, const FMassArchetypeHandle& ArchetypeHandle)
```

Лямбда AST · строки 694–710

```
693 Захват лямбды — [this, &TempFragmentDataMap]
695 Объявляет — const int32 NumEntitiesInArchetype = EntityManager.DebugGetArchetypeEntitiesCount(ArchetypeHandle);
697 Вызывает EntityManager.ForEachArchetypeFragmentType(ArchetypeHandle, [this, &TempFragmentDataMap, &ArchetypeHandle, NumEntitiesInArchetype](const UScriptStruct* FragmentStruct) { if (FragmentStruct) { TSharedPtr<FMassDebuggerFragmentData>* FragmentEntry = TempFragmentDataMap.Find(FragmentStruct); if (FragmentEntry && (*FragmentEntry)) { (*FragmentEntry)->Archetypes.AddUnique(ArchetypeHandle); (*FragmentEntry)->NumEntities += NumEntitiesInArchetype; } } })
```

<a id="sym-1056471"></a>

## FMassDebuggerModel::CacheFragmentData::__anon4bc593050202::__anon4bc593050302

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 698 · function

```
FMassDebuggerModel::CacheFragmentData::__anon4bc593050202::__anon4bc593050302(const UScriptStruct* FragmentStruct)
```

Лямбда AST · строки 698–709

```
697 Захват лямбды — [this, &TempFragmentDataMap, &ArchetypeHandle, NumEntitiesInArchetype]
699 Если (FragmentStruct)
701   Объявляет — TSharedPtr<FMassDebuggerFragmentData>* FragmentEntry = TempFragmentDataMap.Find(FragmentStruct);
703   Если (FragmentEntry && (*FragmentEntry))
705     Вызывает (*FragmentEntry)->Archetypes.AddUnique(ArchetypeHandle)
706     Обновляет (*FragmentEntry)->NumEntities операцией += с NumEntitiesInArchetype
```

<a id="sym-1056472"></a>

## FMassDebuggerModel::CacheFragmentData::__anon4bc593050402

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 729 · function

```
FMassDebuggerModel::CacheFragmentData::__anon4bc593050402(const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B)
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — []
730 Возвращает A->Name.CompareTo(B->Name) <= 0
```

<a id="sym-1056473"></a>

## FMassDebuggerModel::CacheFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 736 · function

```
void FMassDebuggerModel::CacheFragmentData()
```

AST · строки 736–752

```
738 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
739   Вызывает CacheFragmentData(CachedFragmentData, FMassFragmentBitSet::DebugGetAllStructTypes(), false)
740   Вызывает CacheFragmentData(CachedFragmentData, FMassChunkFragmentBitSet::DebugGetAllStructTypes(), true)
741   Вызывает CacheFragmentData(CachedFragmentData, FMassSharedFragmentBitSet::DebugGetAllStructTypes(), true)
742   Вызывает CacheFragmentData(CachedFragmentData, FMassConstSharedFragmentBitSet::DebugGetAllStructTypes(), true)
743   Вызывает FragmentNames.Reset()
744   Вызывает FragmentMap.Reset()
746   Перебор — for (TSharedPtr<FMassDebuggerFragmentData>& Fragment : CachedFragmentData)
748     Вызывает FragmentNames.Add(MakeShared<FString>(Fragment->Name.ToString()))
749     Вызывает FragmentMap.Add(Fragment->Name.ToString(), Fragment)
```

<a id="sym-1056474"></a>

## FMassDebuggerModel::FindFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 754 · function

```
TSharedPtr<FMassDebuggerFragmentData> FMassDebuggerModel::FindFragmentData(const UScriptStruct * FragmentType)
```

AST · строки 754–766

```
756 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
757   Перебор — for (TSharedPtr<FMassDebuggerFragmentData>& FragmentDataPtr : CachedFragmentData)
759     Если (FragmentDataPtr->Fragment.Get() == FragmentType)
761       Возвращает FragmentDataPtr
765 Возвращает nullptr
```

<a id="sym-1056475"></a>

## FMassDebuggerModel::CacheTagData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 768 · function

```
void FMassDebuggerModel::CacheTagData()
```

AST · строки 768–781

```
770 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
771   Вызывает CacheFragmentData(CachedTagData, FMassTagBitSet::DebugGetAllStructTypes(), false)
772   Вызывает TagNames.Reset()
773   Вызывает TagMap.Reset()
775   Перебор — for (TSharedPtr<FMassDebuggerFragmentData>& Tag : CachedTagData)
777     Вызывает TagNames.Add(MakeShared<FString>(Tag->Name.ToString()))
778     Вызывает TagMap.Add(Tag->Name.ToString(), Tag)
```

<a id="sym-1056476"></a>

## FMassDebuggerModel::CacheArchetypesData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 783 · function

```
void FMassDebuggerModel::CacheArchetypesData(TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & OutTransientArchetypesMap)
```

AST · строки 783–797

```
785 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
786   Вызывает CachedAllArchetypes.Reset()
787   Вызывает CachedArchetypeRepresentatives.Reset()
789   Если (Environment)
791     Если (TSharedPtr<const FMassEntityManager> EntityManager = Environment->GetEntityManager())
793       Вызывает StoreArchetypes(*EntityManager, OutTransientArchetypesMap)
```

<a id="sym-1056477"></a>

## FMassDebuggerModel::LoadBreakpointsFromDisk

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 799 · function

```
void FMassDebuggerModel::LoadBreakpointsFromDisk()
```

AST · строки 799–837

```
801 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
802   Вызывает CachedBreakpoints.Reset()
803   Вызывает FMassDebugger::ClearAllBreakpoints()
805   Объявляет — const FString SavedDir = FPaths::ProjectSavedDir() / TEXT("MassDebugger");
806   Объявляет — const FString FullPath = SavedDir / TEXT("Breakpoints.json");
808   Если (FPaths::FileExists(FullPath))
810     Объявляет — FString FileContent;
811     Если (FFileHelper::LoadFileToString(FileContent, *FullPath))
813       Объявляет — TSharedPtr<FJsonObject> RootObj;
814       Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContent);
815       Если (FJsonSerializer::Deserialize(Reader, RootObj) && RootObj.IsValid())
817         Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonBreakpoints = nullptr;
818         Если (RootObj->TryGetArrayField(TEXT("Breakpoints"), JsonBreakpoints))
820           Перебор — for (const TSharedPtr<FJsonValue>& Val : *JsonBreakpoints)
822             Если (TSharedPtr<FJsonObject> Obj = Val->AsObject())
824               Объявляет — TSharedPtr<FMassDebuggerBreakpointData> NewBp = MakeShared<FMassDebuggerBreakpointData>();
825               Если (NewBp->DeserializeFromJson(Obj))
827                 Вызывает CachedBreakpoints.Add(NewBp)
835   Вызывает OnEditorBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1056478"></a>

## FMassDebuggerModel::SaveBreakpointsToDisk

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 839 · function

```
void FMassDebuggerModel::SaveBreakpointsToDisk()
```

AST · строки 839–860

```
841 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
842   Объявляет — const FString FileName = TEXT("Breakpoints.json");
843   Объявляет — const FString SavedDir = FPaths::ProjectSavedDir() / TEXT("MassDebugger");
844   Вызывает IFileManager::Get().MakeDirectory(*SavedDir, /*Tree=*/true)
845   Объявляет — const FString FullPath = SavedDir / FileName;
847   Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShared<FJsonObject>();
848   Объявляет — TArray<TSharedPtr<FJsonValue>> BreakpointsArray;
849   Перебор — for (TSharedPtr<FMassDebuggerBreakpointData>& Breakpoint : CachedBreakpoints)
851     Вызывает BreakpointsArray.Add(MakeShared<FJsonValueObject>(Breakpoint->SerializeToJson()))
853   Вызывает RootObject->SetArrayField(TEXT("Breakpoints"), MoveTemp(BreakpointsArray))
855   Объявляет — FString OutString;
856   Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutString);
857   Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer)
858   Вызывает FFileHelper::SaveStringToFile(OutString, *FullPath)
```

<a id="sym-1056479"></a>

## FMassDebuggerModel::CreateBreakpoint

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 862 · function

```
void FMassDebuggerModel::CreateBreakpoint()
```

AST · строки 862–873

```
864 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
865   Объявляет — TSharedPtr<FMassDebuggerBreakpointData> NewBp = MakeShared<FMassDebuggerBreakpointData>();
866   Вызывает CachedBreakpoints.Add(NewBp)
867   Если (!IsStale())
869     Вызывает NewBp->ApplyToEngine(*this)
871   Вызывает OnEditorBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1056480"></a>

## FMassDebuggerModel::CreateBreakpointFromString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 875 · function

```
void FMassDebuggerModel::CreateBreakpointFromString(const FString & InString)
```

AST · строки 875–889

```
877 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
878   Объявляет — TSharedPtr<FMassDebuggerBreakpointData> NewBp = MakeShared<FMassDebuggerBreakpointData>();
879   Если (NewBp->DeserializeFromJsonString(InString))
881     Вызывает CachedBreakpoints.Add(NewBp)
882     Если (!IsStale())
884       Вызывает NewBp->ApplyToEngine(*this)
886     Вызывает OnEditorBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1056481"></a>

## FMassDebuggerModel::ApplyBreakpointsToCurrentEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 891 · function

```
void FMassDebuggerModel::ApplyBreakpointsToCurrentEnvironment()
```

AST · строки 891–907

```
893 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
894   Если (!IsStale())
896     Вызывает FMassDebugger::ClearAllBreakpoints()
897     Объявляет — const FMassEntityManager& EntityManager = *Environment->EntityManager.Pin();
898     Перебор — for (TSharedPtr<FMassDebuggerBreakpointData>& Breakpoint : CachedBreakpoints)
901       Вызывает Breakpoint->ApplyToEngine(*this, false)
903     Вызывает FMassDebugger::RefreshBreakpoints()
905   Вызывает OnEditorBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1056482"></a>

## FMassDebuggerModel::ReconcileAllBreakpoints

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 909 · function

```
void FMassDebuggerModel::ReconcileAllBreakpoints()
```

AST · строки 909–918

```
911 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
912   Перебор — for (TSharedPtr<FMassDebuggerBreakpointData>& Breakpoint : CachedBreakpoints)
914     Вызывает Breakpoint->ReconcileDataFromNames(*this)
916   Вызывает OnEditorBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1056483"></a>

## FMassDebuggerModel::RemoveAllBreakpoints

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 920 · function

```
void FMassDebuggerModel::RemoveAllBreakpoints()
```

AST · строки 920–926

```
922 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
923   Вызывает CachedBreakpoints.Reset()
924   Вызывает ApplyBreakpointsToCurrentEnvironment()
```

<a id="sym-1056484"></a>

## FMassDebuggerModel::RemoveBreakpoint

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 928 · function

```
void FMassDebuggerModel::RemoveBreakpoint(UE::Mass::Debug::FBreakpointHandle Handle)
```

AST · строки 928–941

```
930 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
931   Цикл — for (int32 i = 0; i < CachedBreakpoints.Num(); i++)
933     Если (CachedBreakpoints[i]->BreakpointInstance.Handle == Handle)
935       Вызывает CachedBreakpoints.RemoveAt(i)
936       Вызывает ApplyBreakpointsToCurrentEnvironment()
937       Завершает вызов без значения
```

<a id="sym-1056485"></a>

## FMassDebuggerBreakpointData::FMassDebuggerBreakpointData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 943 · function

```
FMassDebuggerBreakpointData::FMassDebuggerBreakpointData(const UE::Mass::Debug::FBreakpoint & InBreakpoint,FMassDebuggerModel & Model)
```

AST · строки 943–949

```
945 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
946   Записывает в BreakpointInstance значение InBreakpoint
947   Вызывает ReconcileDataFromEngineBreakpoint(Model)
```

<a id="sym-1056486"></a>

## FMassDebuggerBreakpointData::ReconcileDataFromNames

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 951 · function

```
void FMassDebuggerBreakpointData::ReconcileDataFromNames(FMassDebuggerModel & Model)
```

AST · строки 951–1005

```
953 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
954   Выбор ветви — switch (BreakpointInstance.TriggerType)
956     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute
958       Если (TWeakPtr<FMassDebuggerProcessorData>* Found = Model.ProcessorMap.Find(TriggerName))
960         Если ((TriggerProcessor = (*Found).Pin()))
962           Если (const UMassProcessor* Processor = TriggerProcessor->Processor.Get())
964             Вызывает BreakpointInstance.Trigger.Set<TObjectKey<const UMassProcessor>>(Processor)
968       Выходит из ближайшего цикла или switch — break;
970     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite
971     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentAdd
972     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentRemove
973     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagAdd
974     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagRemove
976       Если (TWeakPtr<FMassDebuggerFragmentData>* Found = Model.FragmentMap.Find(TriggerName))
978         Если ((TriggerFragment = (*Found).Pin()))
980           Если (const UScriptStruct* Fragment = TriggerFragment->Fragment.Get())
982             Вызывает BreakpointInstance.Trigger.Set<TObjectKey<const UScriptStruct>>(Fragment)
986       Выходит из ближайшего цикла или switch — break;
988     Ветка default
989       Выходит из ближайшего цикла или switch — break;
992   Если (BreakpointInstance.FilterType == UE::Mass::Debug::FBreakpoint::EFilterType::Query)
994     Если (TWeakPtr<UE::MassDebugger::FEditableQuery>* Found = Model.QueryMap.Find(FilterName))
996       Записывает в FilterQuery значение (*Found).Pin()
997       Если (!Model.IsStale())
999         Объявляет — TSharedPtr<FMassEntityManager> EntityManager = Model.Environment->GetMutableEntityManager();
1000         Вызывает BreakpointInstance.Filter.Set<FMassFragmentRequirements>(FilterQuery->BuildEntityQuery(EntityManager.ToSharedRef()))
```

<a id="sym-1056487"></a>

## FMassDebuggerBreakpointData::ReconcileDataFromEngineBreakpoint

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1007 · function

```
void FMassDebuggerBreakpointData::ReconcileDataFromEngineBreakpoint(FMassDebuggerModel & Model)
```

AST · строки 1007–1048

```
1009 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1010   Выбор ветви — switch (BreakpointInstance.TriggerType)
1012     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute
1013       Если (BreakpointInstance.Trigger.IsType<TObjectKey<const UMassProcessor>>())
1015         Объявляет — const UMassProcessor* Proc = BreakpointInstance.Trigger.Get<TObjectKey<const UMassProcessor>>().ResolveObjectPtr();
1017         Если (Proc)
1019           Записывает в TriggerProcessor значение Model.GetProcessorDataChecked(*Proc)
1020           Записывает в TriggerName значение TriggerProcessor->Name
1023       Выходит из ближайшего цикла или switch — break;
1025     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite
1026     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentAdd
1027     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentRemove
1028     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagAdd
1029     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagRemove
1031       Если (BreakpointInstance.Trigger.IsType<TObjectKey<const UScriptStruct>>())
1033         Объявляет — const UScriptStruct* StructType = BreakpointInstance.Trigger.Get<TObjectKey<const UScriptStruct>>().ResolveObjectPtr();
1034         Если (StructType)
1036           Если ((TriggerFragment = Model.FindFragmentData(StructType)))
1038             Записывает в TriggerName значение TriggerFragment->Name.ToString()
1042       Выходит из ближайшего цикла или switch — break;
1044     Ветка default
1045       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1056488"></a>

## FMassDebuggerBreakpointData::ApplyToEngine

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1050 · function

```
void FMassDebuggerBreakpointData::ApplyToEngine(FMassDebuggerModel & Model,bool bRefreshEngineBreakpoints)
```

AST · строки 1050–1084

```
1052 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1053   Если (Model.IsStale())
1055     Завершает вызов без значения
1058   Объявляет — TSharedPtr<FMassEntityManager> EntityManager = Model.Environment->GetMutableEntityManager();
1060   Если (FMassDebugger::FEnvironment* Environment = FMassDebugger::FindEnvironmentForEntityManager(*EntityManager))
1062     Если (BreakpointInstance.FilterType == UE::Mass::Debug::FBreakpoint::EFilterType::Query && !BreakpointInstance.Filter.IsType<FMassFragmentRequirements>() && FilterQuery.IsValid())
1066       Вызывает BreakpointInstance.Filter.Set<FMassFragmentRequirements>(FilterQuery->BuildEntityQuery(EntityManager.ToSharedRef()))
1069     Если (UE::Mass::Debug::FBreakpoint* Breakpoint = Environment->FindBreakpointByHandle(BreakpointInstance.Handle))
1071       Записывает в *Breakpoint значение BreakpointInstance
1073     Иначе
1075       Объявляет — UE::Mass::Debug::FBreakpoint& NewBreakpoint = FMassDebugger::CreateBreakpoint(*EntityManager);
1076       Записывает в NewBreakpoint значение BreakpointInstance
1078     Если (bRefreshEngineBreakpoints)
1080       Вызывает FMassDebugger::RefreshBreakpoints()
```

<a id="sym-1056489"></a>

## FMassDebuggerBreakpointData::SerializeToJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1086 · function

```
TSharedPtr<FJsonObject> FMassDebuggerBreakpointData::SerializeToJson() const
```

AST · строки 1086–1152

```
1088 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1090 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1091   Вызывает JsonObject->SetBoolField(TEXT("Enabled"), BreakpointInstance.bEnabled)
1092   Вызывает JsonObject->SetStringField(TEXT("TriggerType"), UE::Mass::Debug::FBreakpoint::TriggerTypeToString(BreakpointInstance.TriggerType))
1093   Вызывает JsonObject->SetStringField(TEXT("FilterType"),UE::Mass::Debug::FBreakpoint::FilterTypeToString(BreakpointInstance.FilterType))
1095   Выбор ветви — switch (BreakpointInstance.TriggerType)
1097     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute
1098       Если (TriggerProcessor.IsValid())
1100         Вызывает JsonObject->SetStringField(TEXT("ProcessorName"),TriggerProcessor->Name)
1102       Иначе
1104         Вызывает JsonObject->SetStringField(TEXT("ProcessorName"), TriggerName)
1106       Выходит из ближайшего цикла или switch — break;
1108     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite
1109     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentAdd
1110     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentRemove
1111     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagAdd
1112     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagRemove
1113       Если (TriggerFragment.IsValid())
1115         Вызывает JsonObject->SetStringField(TEXT("FragmentName"),TriggerFragment->Name.ToString())
1117       Иначе
1119         Вызывает JsonObject->SetStringField(TEXT("FragmentName"), TriggerName)
1121       Выходит из ближайшего цикла или switch — break;
1123     Ветка default
1124       Выходит из ближайшего цикла или switch — break;
1127   Выбор ветви — switch (BreakpointInstance.FilterType)
1129     Ветка UE::Mass::Debug::FBreakpoint::EFilterType::SpecificEntity
1131       Объявляет — const FMassEntityHandle& Handle = BreakpointInstance.Filter.Get<FMassEntityHandle>();
1132       Вызывает JsonObject->SetNumberField(TEXT("EntityIndex"), Handle.Index)
1133       Вызывает JsonObject->SetNumberField(TEXT("EntitySerialNumber"), Handle.SerialNumber)
1134       Выходит из ближайшего цикла или switch — break;
1136     Ветка UE::Mass::Debug::FBreakpoint::EFilterType::Query
1137       Если (FilterQuery.IsValid())
1139         Вызывает JsonObject->SetStringField(TEXT("FilterQueryName"),FilterQuery->Name)
1141       Иначе
1143         Вызывает JsonObject->SetStringField(TEXT("FilterQueryName"), FilterName)
1145       Выходит из ближайшего цикла или switch — break;
1147     Ветка default
1148       Выходит из ближайшего цикла или switch — break;
1151 Возвращает JsonObject
```

<a id="sym-1056490"></a>

## FMassDebuggerBreakpointData::DeserializeFromJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1154 · function

```
bool FMassDebuggerBreakpointData::DeserializeFromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 1154–1237

```
1156 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1157   Если (!JsonObject.IsValid())
1159     Возвращает false
1162   Записывает в BreakpointInstance.bEnabled значение false
1163   Вызывает JsonObject->TryGetBoolField(TEXT("Enabled"), BreakpointInstance.bEnabled)
1166   Объявляет — FString TriggerTypeStr;
1167   Если (JsonObject->TryGetStringField(TEXT("TriggerType"), TriggerTypeStr))
1169     Вызывает UE::Mass::Debug::FBreakpoint::StringToTriggerType(TriggerTypeStr, BreakpointInstance.TriggerType)
1173   Вызывает TriggerProcessor.Reset()
1174   Вызывает TriggerFragment.Reset()
1176   Выбор ветви — switch (BreakpointInstance.TriggerType)
1178     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute
1180       Если (!JsonObject->TryGetStringField(TEXT("ProcessorName"), TriggerName))
1182         Возвращает false
1184       Выходит из ближайшего цикла или switch — break;
1186     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite
1187     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentAdd
1188     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentRemove
1189     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagAdd
1190     Ветка UE::Mass::Debug::FBreakpoint::ETriggerType::TagRemove
1192       Если (!JsonObject->TryGetStringField(TEXT("FragmentName"), TriggerName))
1194         Возвращает false
1196       Выходит из ближайшего цикла или switch — break;
1198     Ветка default
1199       Выходит из ближайшего цикла или switch — break;
1203   Объявляет — FString FilterTypeStr;
1204   Если (JsonObject->TryGetStringField(TEXT("FilterType"), FilterTypeStr))
1206     Вызывает UE::Mass::Debug::FBreakpoint::StringToFilterType(FilterTypeStr, BreakpointInstance.FilterType)
1210   Вызывает FilterQuery.Reset()
1212   Выбор ветви — switch (BreakpointInstance.FilterType)
1214     Ветка UE::Mass::Debug::FBreakpoint::EFilterType::SpecificEntity
1216       Объявляет — int32 EntityIndex = JsonObject->GetIntegerField(TEXT("EntityIndex"));
1217       Объявляет — int32 EntitySerialNumber = JsonObject->GetIntegerField(TEXT("EntitySerialNumber"));
1218       Вызывает BreakpointInstance.Filter.Set<FMassEntityHandle>(FMassEntityHandle(EntityIndex, EntitySerialNumber))
1219       Выходит из ближайшего цикла или switch — break;
1221     Ветка UE::Mass::Debug::FBreakpoint::EFilterType::Query
1223       Если (!JsonObject->TryGetStringField(TEXT("FilterQueryName"), FilterName))
1225         Возвращает false
1227       Выходит из ближайшего цикла или switch — break;
1229     Ветка default
1230       Выходит из ближайшего цикла или switch — break;
1233   Возвращает true
1234   Ветка препроцессора — #else
1235     Возвращает false
```

<a id="sym-1056491"></a>

## FMassDebuggerBreakpointData::DeserializeFromJsonString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1239 · function

```
bool FMassDebuggerBreakpointData::DeserializeFromJsonString(const FString & JsonString)
```

AST · строки 1239–1254

```
1241 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1242   Объявляет — TSharedPtr<FJsonObject> JsonObject;
1243   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
1245   Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
1247     Возвращает false
1250   Возвращает DeserializeFromJson(JsonObject)
1251   Ветка препроцессора — #else
1252     Возвращает false
```

<a id="sym-1056492"></a>

## FMassDebuggerModel::MinDistanceToSelectedArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1257 · function

```
float FMassDebuggerModel::MinDistanceToSelectedArchetypes(const TSharedPtr<FMassDebuggerArchetypeData> & InArchetypeData) const
```

AST · строки 1257–1265

```
1259 Объявляет — float MinDistance = MAX_flt;
1260 Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& SelectedArchetype : SelectedArchetypes)
1262   Записывает в MinDistance значение FMath::Min(MinDistance, ArchetypeDistances[SelectedArchetype->Index][InArchetypeData->Index])
1264 Возвращает MinDistance
```

<a id="sym-1056493"></a>

## FMassDebuggerModel::StoreArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1267 · function

```
void FMassDebuggerModel::StoreArchetypes(const FMassEntityManager & EntityManager,TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & OutTransientArchetypesMap)
```

AST · строки 1267–1324

```
1269 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1270   Объявляет — TArray<FMassArchetypeHandle> ArchetypeHandles = FMassDebugger::GetAllArchetypes(EntityManager);
1272   Вызывает CachedAllArchetypes.Reset(ArchetypeHandles.Num())
1274   Объявляет — int32 MaxBitsUsed = 0;
1277   Перебор — for (FMassArchetypeHandle& ArchetypeHandle : ArchetypeHandles)
1279     Объявляет — FMassDebuggerArchetypeData* ArchetypeDataPtr = new FMassDebuggerArchetypeData(ArchetypeHandle);
1280     Записывает в ArchetypeDataPtr->Index значение CachedAllArchetypes.Add(MakeShareable(ArchetypeDataPtr))
1281     Вызывает OutTransientArchetypesMap.Add(ArchetypeHandle, CachedAllArchetypes.Last())
1283     Записывает в MaxBitsUsed значение FMath::Max(MaxBitsUsed, ArchetypeDataPtr->GetTotalBitsUsedCount())
1288 Вызывает ArchetypeDistances.Reset()
1289 Вызывает ArchetypeDistances.AddDefaulted(CachedAllArchetypes.Num())
1290 Цикл — for (int i = 0; i < CachedAllArchetypes.Num(); ++i)
1292   Вызывает ArchetypeDistances[i].AddDefaulted(CachedAllArchetypes.Num())
1295 Цикл — for (int i = 0; i < CachedAllArchetypes.Num(); ++i)
1297   Цикл — for (int k = i + 1; k < CachedAllArchetypes.Num(); ++k)
1299     Объявляет — const float Distance = UE::Mass::Debugger::Private::CalcArchetypeBitDistance(*CachedAllArchetypes[i].Get(), *CachedAllArchetypes[k].Get());
1300     Записывает в ArchetypeDistances[i][k] значение Distance
1301     Записывает в ArchetypeDistances[k][i] значение Distance
1306 Объявляет — TMap<FString, TSharedPtr<FMassDebuggerArchetypeData>> ArchetypeNameMap;
1307 Перебор — for (TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : CachedAllArchetypes)
1309   Если (const TSharedPtr<FMassDebuggerArchetypeData>* Representative = ArchetypeNameMap.Find(ArchetypeData->PrimaryDebugName))
1311     Вызывает (*Representative)->Children.Add(ArchetypeData)
1312     Записывает в ArchetypeData->Parent значение *Representative
1314   Иначе
1316     Вызывает ArchetypeNameMap.Add(ArchetypeData->PrimaryDebugName, ArchetypeData)
1320 Перебор — for (auto& KeyValue : ArchetypeNameMap)
1322   Вызывает CachedArchetypeRepresentatives.Add(KeyValue.Value)
```

<a id="sym-1056494"></a>

## FMassDebuggerModel::GetDisplayName

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1326 · function

```
FText FMassDebuggerModel::GetDisplayName() const
```

AST · строки 1326–1340

```
1328 Если (!Environment)
1330   Возвращает LOCTEXT("PickEnvironment", "Pick Environment")
1332 Иначе
1332   Если (IsStale())
1334     Возвращает FText::FromString(FString::Printf(TEXT("(%s) %s") , *(LOCTEXT("StaleEnvironmentPrefix", "Stale").ToString()) , *EnvironmentDisplayName))
1339 Возвращает FText::FromString(Environment->GetDisplayName())
```

<a id="sym-1056495"></a>

## FMassDebuggerModel::MarkAsStale

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1342 · function

```
void FMassDebuggerModel::MarkAsStale()
```

AST · строки 1342–1348

```
1344 Если (Environment)
1346   Записывает в Environment->World значение nullptr
```

<a id="sym-1056496"></a>

## FMassDebuggerModel::IsStale

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1350 · function

```
bool FMassDebuggerModel::IsStale() const
```

AST · строки 1350–1360

```
1352 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1353   Возвращает Environment.IsValid() == false || Environment->EntityManager.IsValid() == false || FMassDebugger::IsEntityManagerInitialized(*Environment->EntityManager.Pin()) == false || (Environment->NeedsValidWorld() == true && Environment->IsWorldValid() == false)
1357   Ветка препроцессора — #else
1358     Возвращает true
```

<a id="sym-1056497"></a>

## FMassDebuggerModel::GetProcessorDataChecked

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1362 · function

```
const TSharedPtr<FMassDebuggerProcessorData> & FMassDebuggerModel::GetProcessorDataChecked(const UMassProcessor & Processor) const
```

Границы Ctags · строки 1362–1377

```
1364 Вызывает check(AllCachedProcessors.Num())
1366 Объявляет — const uint32 ProcessorHash = UE::Mass::Debugger::Private::CalcProcessorHash(Processor);
1367 Объявляет — auto SearchPredicate = [ProcessorHash](const TSharedPtr<FMassDebuggerProcessorData>& Element) { return Element->ProcessorHash == ProcessorHash; };
1373 Объявляет — const TSharedPtr<FMassDebuggerProcessorData>* DataFound = AllCachedProcessors.FindByPredicate(SearchPredicate);
1375 Вызывает check(DataFound)
1376 Возвращает *DataFound
```

<a id="sym-1056498"></a>

## FMassDebuggerModel::GetProcessorDataChecked::__anon4bc593050502

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1368 · function

```
FMassDebuggerModel::GetProcessorDataChecked::__anon4bc593050502(const TSharedPtr<FMassDebuggerProcessorData>& Element)
```

Лямбда AST · строки 1368–1370

```
1367 Захват лямбды — [ProcessorHash]
1369 Возвращает Element->ProcessorHash == ProcessorHash
```

<a id="sym-1056499"></a>

## FMassDebuggerModel::RegisterEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1379 · function

```
void FMassDebuggerModel::RegisterEntitiesView(TSharedRef<SMassEntitiesView> EntitiesView,int32 Index)
```

AST · строки 1379–1386

```
1381 Если (EntityViews.Num() < (Index + 1))
1383   Вызывает EntityViews.SetNum(Index + 1)
1385 Записывает в EntityViews[Index] значение EntitiesView
```

<a id="sym-1056500"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1388 · function

```
void FMassDebuggerModel::ShowEntitiesView(int Index,FMassArchetypeHandle ArchetypeHandle)
```

AST · строки 1388–1396

```
1390 Объявляет — TWeakPtr<SMassEntitiesView> View = ShowEntitiesView(Index);
1391 Если (!View.IsValid())
1393   Завершает вызов без значения
1395 Вызывает View.Pin()->ShowEntities(ArchetypeHandle)
```

<a id="sym-1056501"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1398 · function

```
void FMassDebuggerModel::ShowEntitiesView(int Index,TArray<FMassEntityHandle> EntitieHandles)
```

AST · строки 1398–1406

```
1400 Объявляет — TWeakPtr<SMassEntitiesView> View = ShowEntitiesView(Index);
1401 Если (!View.IsValid())
1403   Завершает вызов без значения
1405 Вызывает View.Pin()->ShowEntities(EntitieHandles)
```

<a id="sym-1056502"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1408 · function

```
void FMassDebuggerModel::ShowEntitiesView(int Index,FMassEntityQuery & Query)
```

AST · строки 1408–1416

```
1410 Объявляет — TWeakPtr<SMassEntitiesView> View = ShowEntitiesView(Index);
1411 Если (!View.IsValid())
1413   Завершает вызов без значения
1415 Вызывает View.Pin()->ShowEntities(Query)
```

<a id="sym-1056503"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1418 · function

```
void FMassDebuggerModel::ShowEntitiesView(int Index,TConstArrayView<FMassEntityQuery * > InQueries)
```

AST · строки 1418–1426

```
1420 Объявляет — TWeakPtr<SMassEntitiesView> View = ShowEntitiesView(Index);
1421 Если (!View.IsValid())
1423   Завершает вызов без значения
1425 Вызывает View.Pin()->ShowEntities(InQueries)
```

<a id="sym-1056504"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1428 · function

```
TWeakPtr<SMassEntitiesView> FMassDebuggerModel::ShowEntitiesView(int32 Index)
```

AST · строки 1428–1441

```
1430 Если (DebuggerWindow.IsValid())
1432   Вызывает DebuggerWindow.Pin()->ShowEntitesView()
1435 Вызывает check(Index < MaxEntityViewCount)
1436 Если (EntityViews.Num() < (Index + 1))
1440 Возвращает EntityViews[Index]
```

<a id="sym-1056505"></a>

## FMassDebuggerModel::ResetEntitiesViews

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1443 · function

```
void FMassDebuggerModel::ResetEntitiesViews()
```

AST · строки 1443–1452

```
1445 Цикл — for (int i = 0; i < MaxEntityViewCount; i++)
1447   Если (EntityViews[i].IsValid())
1449     Вызывает EntityViews[i].Pin()->ClearEntities()
```

<a id="sym-1056506"></a>

## FMassDebuggerModel::RegisterQueryEditor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1454 · function

```
void FMassDebuggerModel::RegisterQueryEditor(TSharedRef<UE::MassDebugger::SQueryEditorView> InQueryEditorView)
```

Выполняет присваивание QueryEditorView из InQueryEditorView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1454–1457

```
1456 Записывает в QueryEditorView значение InQueryEditorView
```

<a id="sym-1056507"></a>

## FMassDebuggerModel::ShowQueryInEditor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1459 · function

```
void FMassDebuggerModel::ShowQueryInEditor(const FMassEntityQuery & InQuery,const FString & InQueryName)
```

AST · строки 1459–1470

```
1461 Если (TSharedPtr<SMassDebugger> SharedDebugger = DebuggerWindow.Pin())
1463   Вызывает SharedDebugger->ShowQueryEditorView()
1466 Если (TSharedPtr<UE::MassDebugger::SQueryEditorView> SharedEditor = QueryEditorView.Pin())
1468   Вызывает SharedEditor->ShowQuery(InQuery, InQueryName)
```

<a id="sym-1056508"></a>

## FMassDebuggerModel::ResetSelectedArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1472 · function

```
void FMassDebuggerModel::ResetSelectedArchetypes()
```

AST · строки 1472–1479

```
1474 Перебор — for (TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : SelectedArchetypes)
1476   Записывает в ArchetypeData->bIsSelected значение false
1478 Вызывает SelectedArchetypes.Reset()
```

<a id="sym-1056509"></a>

## FMassDebuggerModel::ResetSelectedProcessors

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1481 · function

```
void FMassDebuggerModel::ResetSelectedProcessors()
```

AST · строки 1481–1490

```
1484 Перебор — for (TSharedPtr<FMassDebuggerProcessorData>& ProcessorData : AllCachedProcessors)
1486   Вызывает check(ProcessorData.IsValid())
1487   Записывает в ProcessorData->Selection значение EMassDebuggerProcessorSelection::None
1489 Вызывает SelectedProcessors.Reset()
```

<a id="sym-1056510"></a>

## FMassDebuggerModel::OnEntitySelected

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1492 · function

```
void FMassDebuggerModel::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

AST · строки 1492–1520

```
1494 Если (!Environment || Environment->GetEntityManager().Get() != &EntityManager)
1497   Завершает вызов без значения
1500 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntity(EntityHandle);
1501 Если (ArchetypeHandle.IsValid() == false)
1503   Завершает вызов без значения
1506 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1507   Объявляет — const uint32 ArchetypeHash = FMassDebugger::GetArchetypeComposition(ArchetypeHandle).CalculateHash();
1508   Ветка препроцессора — #else
1509     Объявляет — const uint32 ArchetypeHash = 0;
1511 Объявляет — TSharedPtr<FMassDebuggerArchetypeData>* DebuggerArchetypeData = CachedAllArchetypes.FindByPredicate([ArchetypeHash](const TSharedPtr<FMassDebuggerArchetypeData>& Element) { return Element.IsValid() && Element->CompositionHash == ArchetypeHash; });
1516 Если (DebuggerArchetypeData)
1518   Вызывает SelectArchetypes(MakeArrayView(DebuggerArchetypeData, 1), ESelectInfo::Direct)
```

<a id="sym-1056511"></a>

## FMassDebuggerModel::OnEntitySelected::__anon4bc593050602

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1512 · function

```
FMassDebuggerModel::OnEntitySelected::__anon4bc593050602(const TSharedPtr<FMassDebuggerArchetypeData>& Element)
```

Лямбда AST · строки 1512–1514

```
1511 Захват лямбды — [ArchetypeHash]
1513 Возвращает Element.IsValid() && Element->CompositionHash == ArchetypeHash
```

<a id="sym-1056512"></a>

## FMassDebuggerModel::OnBreakpointsChanged

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1522 · function

```
void FMassDebuggerModel::OnBreakpointsChanged()
```

AST · строки 1522–1556

```
1524 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
1525   Если (IsStale())
1527     Завершает вызов без значения
1529   Если (TSharedPtr<const FMassEntityManager> EntityManager = Environment->GetEntityManager())
1531     Цикл — for (int i = CachedBreakpoints.Num() - 1; i >= 0; i--)
1533       Объявляет — TSharedPtr<FMassDebuggerBreakpointData>& BreakData = CachedBreakpoints[i];
1534       Объявляет — UE::Mass::Debug::FBreakpoint* EngineBreakpoint = FMassDebugger::FindBreakpoint(*EntityManager, BreakData->BreakpointInstance.Handle);
1535       Если (EngineBreakpoint)
1537         Записывает в BreakData->BreakpointInstance значение *EngineBreakpoint
1540     Объявляет — TArray<UE::Mass::Debug::FBreakpoint>& Breakpoints = FMassDebugger::GetBreakpoints(*EntityManager);
1541     Перебор — for (UE::Mass::Debug::FBreakpoint& EngineBreakpoint : Breakpoints)
1543       Объявляет — bool Exists = Algo::AnyOf(CachedBreakpoints, [InId = EngineBreakpoint.Handle](const TSharedPtr<FMassDebuggerBreakpointData>& BpData) { return BpData->BreakpointInstance.Handle == InId; });
1547       Если (!Exists)
1549         Объявляет — TSharedPtr<FMassDebuggerBreakpointData> NewBp = MakeShared<FMassDebuggerBreakpointData>(EngineBreakpoint, *this);
1550         Вызывает CachedBreakpoints.Add(NewBp)
1553     Вызывает OnEditorBreakpointsChangedDelegate.Broadcast()
```

<a id="sym-1056513"></a>

## FMassDebuggerModel::OnBreakpointsChanged::__anon4bc593050702

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1544 · function

```
FMassDebuggerModel::OnBreakpointsChanged::__anon4bc593050702(const TSharedPtr<FMassDebuggerBreakpointData>& BpData)
```

Лямбда AST · строки 1544–1546

```
1543 Захват лямбды — [InId = EngineBreakpoint.Handle]
1545 Возвращает BpData->BreakpointInstance.Handle == InId
```

<a id="sym-1056514"></a>

## FMassDebuggerModel::SelectFragment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1558 · function

```
void FMassDebuggerModel::SelectFragment(FName InFragementName)
```

AST · строки 1558–1562

```
1560 Записывает в SelectedFragmentName значение InFragementName
1561 Вызывает OnFragmentSelectedDelegate.Broadcast(SelectedFragmentName)
```

<a id="sym-1056515"></a>

## FMassDebuggerModel::GetSelectedFragment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1564 · function

```
FName FMassDebuggerModel::GetSelectedFragment()
```

AST · строки 1564–1567

```
1566 Возвращает SelectedFragmentName
```

<a id="sym-1056516"></a>

## FMassDebuggerModel::LoadQueriesFromDisk

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1569 · function

```
void FMassDebuggerModel::LoadQueriesFromDisk()
```

AST · строки 1569–1606

```
1571 Объявляет — const FString SavedDir = FPaths::ProjectSavedDir() / TEXT("MassDebugger");
1572 Объявляет — const FString FullPath = SavedDir / TEXT("Queries.json");
1574 Вызывает QueryList.Empty()
1576 Если (FPaths::FileExists(FullPath))
1578   Объявляет — FString FileContent;
1579   Если (FFileHelper::LoadFileToString(FileContent, *FullPath))
1581     Объявляет — TSharedPtr<FJsonObject> RootObj;
1582     Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContent);
1583     Если (FJsonSerializer::Deserialize(Reader, RootObj) && RootObj.IsValid())
1585       Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonQueries = nullptr;
1586       Если (RootObj->TryGetArrayField(TEXT("Queries"), JsonQueries))
1588         Перебор — for (const auto& Val : *JsonQueries)
1590           Если (TSharedPtr<FJsonObject> Obj = Val->AsObject())
1592             Объявляет — TSharedPtr<UE::MassDebugger::FEditableQuery> NewQ = MakeShared<UE::MassDebugger::FEditableQuery>();
1593             Если (NewQ->DeserializeFromJson(Obj))
1595               Вызывает QueryNames.Add(MakeShared<FString>(NewQ->Name))
1596               Вызывает QueryMap.Add(NewQ->Name, NewQ)
1597               Вызывает QueryList.Add(MoveTemp(NewQ))
1605 Вызывает RefreshQueries()
```

<a id="sym-1056517"></a>

## FMassDebuggerModel::RefreshQueries

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1608 · function

```
void FMassDebuggerModel::RefreshQueries()
```

AST · строки 1608–1740

```
1611 Цикл — for (int32 Index = QueryList.Num() - 1; Index >= 0; --Index)
1613   Если (!QueryList[Index].IsValid())
1615     Вызывает QueryList.RemoveAt(Index)
1620 Объявляет — const int32 Count = QueryList.Num();
1622 Объявляет — TArray<FString> OriginalNames;
1623 Вызывает OriginalNames.Reserve(Count)
1624 Перебор — for (const TSharedPtr<UE::MassDebugger::FEditableQuery>& QueryPtr : QueryList)
1626   Вызывает OriginalNames.Add(QueryPtr.IsValid() ? QueryPtr->Name : FString())
1629 Объявляет — TArray<bool> Collides;
1630 Вызывает Collides.Init(false, Count)
1631 Объявляет — TMap<FString, int32> MaxSuffix;
1633 Цикл — for (int32 i = 0; i < Count; ++i)
1635   Объявляет — const FString& Name = OriginalNames[i];
1636   Объявляет — FString Base = Name;
1637   Объявляет — int32 UnderscoreIdx;
1638   Если (Name.FindLastChar(TEXT('_'), UnderscoreIdx))
1640     Объявляет — const FString Sfx = Name.Mid(UnderscoreIdx + 1);
1641     Если (Sfx.IsNumeric())
1643       Записывает в Base значение Name.Left(UnderscoreIdx)
1644       Записывает в MaxSuffix.FindOrAdd(Base) значение FMath::Max(MaxSuffix.FindOrAdd(Base), FCString::Atoi(*Sfx))
1647   Иначе
1649     Вызывает MaxSuffix.FindOrAdd(Base)
1652   Цикл — for (int32 j = 0; j < i; ++j)
1654     Если (OriginalNames[j].Compare(Name, ESearchCase::IgnoreCase) == 0)
1656       Записывает в Collides[i] значение true
1657       Выходит из ближайшего цикла или switch — break;
1662 Цикл — for (int32 i = 0; i < Count; ++i)
1664   Если (!Collides[i] || !QueryList[i].IsValid())
1666     Записывает в QueryList[i]->Name значение OriginalNames[i]
1667     Переходит к следующей итерации — continue;
1670   Объявляет — const FString& Name = OriginalNames[i];
1671   Объявляет — FString Base = Name;
1672   Объявляет — int32 UnderscoreIdx;
1673   Если (Name.FindLastChar(TEXT('_'), UnderscoreIdx))
1675     Объявляет — const FString Sfx = Name.Mid(UnderscoreIdx + 1);
1676     Если (Sfx.IsNumeric())
1678       Записывает в Base значение Name.Left(UnderscoreIdx)
1681   Объявляет — int32& Next = MaxSuffix.FindOrAdd(Base);
1682   Объявляет — const FString NewName = FString::Printf(TEXT("%s_%d"), *Base, ++Next);
1683   Записывает в QueryList[i]->Name значение NewName
1689 Объявляет — TArray<TSharedPtr<FString>> NewQueryNames;
1690 Вызывает NewQueryNames.Reserve(QueryList.Num())
1692 Перебор — for (const TSharedPtr<UE::MassDebugger::FEditableQuery>& QueryPtr : QueryList)
1694   Объявляет — const FString& DesiredName = QueryPtr->Name;
1697   Объявляет — TSharedPtr<FString> ExistingNamePtr;
1698   Перебор — for (const TSharedPtr<FString>& NamePtr : QueryNames)
1700     Если (NamePtr.IsValid() && *NamePtr == DesiredName)
1702       Записывает в ExistingNamePtr значение NamePtr
1703       Выходит из ближайшего цикла или switch — break;
1707   Если (ExistingNamePtr.IsValid())
1709     Вызывает NewQueryNames.Add(ExistingNamePtr)
1711   Иначе
1713     Вызывает NewQueryNames.Add(MakeShared<FString>(DesiredName))
1717 Записывает в QueryNames значение MoveTemp(NewQueryNames)
1719 Объявляет — TSet<FString> ValidNames;
1720 Вызывает ValidNames.Reserve(QueryList.Num())
1721 Перебор — for (const TSharedPtr<UE::MassDebugger::FEditableQuery>& QueryPtr : QueryList)
1723   Вызывает ValidNames.Add(QueryPtr->Name)
1726 Цикл — for (auto It = QueryMap.CreateIterator(); It; ++It)
1728   Если (!ValidNames.Contains(It->Key))
1730     Вызывает It.RemoveCurrent()
1734 Перебор — for (const TSharedPtr<UE::MassDebugger::FEditableQuery>& QueryPtr : QueryList)
1736   Вызывает QueryMap.Add(QueryPtr->Name, QueryPtr)
1739 Вызывает OnQueriesChangedDelegate.Broadcast()
```

<a id="sym-1056518"></a>

## UE::MassDebugger::FEditableQuery::InitFromEntityQuery

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1744 · function

```
void UE::MassDebugger::FEditableQuery::InitFromEntityQuery(const FMassEntityQuery & InQuery,FMassDebuggerModel & DebuggerModel)
```

AST · строки 1744–1793

```
1746 Вызывает FragmentRequirements.Reset()
1748 Перебор — for (const FMassFragmentRequirementDescription& Desc : InQuery.GetFragmentRequirements())
1750   Объявляет — TSharedPtr<FFragmentEntry> Entry = MakeShared<FFragmentEntry>();
1751   Записывает в Entry->StructType значение Desc.StructType
1752   Записывает в Entry->AccessMode значение Desc.AccessMode
1753   Записывает в Entry->Presence значение Desc.Presence
1754   Вызывает FragmentRequirements.Add(Entry)
1757 Объявляет — const FMassTagBitSet& AllTags = InQuery.GetRequiredAllTags();
1758 Объявляет — const FMassTagBitSet& AnyTags = InQuery.GetRequiredAnyTags();
1759 Объявляет — const FMassTagBitSet& OptionalTags = InQuery.GetRequiredOptionalTags();
1760 Объявляет — const FMassTagBitSet& NoneTags = InQuery.GetRequiredNoneTags();
1762 Перебор — for (const TSharedPtr<FMassDebuggerFragmentData>& TagData : DebuggerModel.CachedTagData)
1764   Объявляет — const UScriptStruct* StructType = TagData->Fragment.Get();
1765   Объявляет — EMassFragmentPresence Presence = EMassFragmentPresence::All;
1767   Если (AllTags.Contains(StructType))
1769     Записывает в Presence значение EMassFragmentPresence::All
1771   Иначе
1771     Если (AnyTags.Contains(StructType))
1773       Записывает в Presence значение EMassFragmentPresence::Any
1775     Иначе
1775       Если (OptionalTags.Contains(StructType))
1777         Записывает в Presence значение EMassFragmentPresence::Optional
1779       Иначе
1779         Если (NoneTags.Contains(StructType))
1781           Записывает в Presence значение EMassFragmentPresence::None
1783         Иначе
1785           Переходит к следующей итерации — continue;
1788   Объявляет — TSharedPtr<FFragmentEntry> Entry = MakeShared<FFragmentEntry>();
1789   Записывает в Entry->StructType значение StructType
1790   Записывает в Entry->Presence значение Presence
1791   Вызывает TagRequirements.Add(Entry)
```

<a id="sym-1056519"></a>

## UE::MassDebugger::FEditableQuery::BuildEntityQuery

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1795 · function

```
FMassEntityQuery UE::MassDebugger::FEditableQuery::BuildEntityQuery(const TSharedRef<FMassEntityManager> EntityManager)
```

AST · строки 1795–1823

```
1797 Объявляет — FMassEntityQuery Query;
1799 Вызывает Query.Initialize(EntityManager)
1801 Объявляет — TSet<const UScriptStruct*> UsedFragments;
1802 Перебор — for (TSharedPtr<FFragmentEntry>& Fragment : FragmentRequirements)
1804   Объявляет — const UScriptStruct* RawStruct = Fragment->StructType.Get();
1805   Если (ensure(RawStruct) && !UsedFragments.Contains(RawStruct))
1807     Вызывает UsedFragments.Add(RawStruct)
1808     Вызывает Query.AddRequirement(RawStruct, Fragment->AccessMode, Fragment->Presence)
1812 Вызывает UsedFragments.Reset()
1813 Перебор — for (TSharedPtr<FFragmentEntry>& TagEntry : TagRequirements)
1815   Объявляет — const UScriptStruct* RawStruct = TagEntry->StructType.Get();
1816   Если (ensure(RawStruct) && !UsedFragments.Contains(RawStruct))
1818     Вызывает UsedFragments.Add(RawStruct)
1819     Вызывает Query.AddTagRequirement(*RawStruct, TagEntry->Presence)
1822 Возвращает Query
```

<a id="sym-1056520"></a>

## UE::MassDebugger::FFragmentEntry::SerializeToJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1825 · function

```
TSharedPtr<FJsonObject> UE::MassDebugger::FFragmentEntry::SerializeToJson() const
```

AST · строки 1825–1838

```
1827 Если (!StructType.IsValid())
1829   Возвращает nullptr
1831 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1833 Вызывает JsonObject->SetStringField(TEXT("StructType"), StructType->GetPathName())
1834 Вызывает JsonObject->SetStringField(TEXT("AccessMode"), StaticEnum<EMassFragmentAccess>()->GetNameStringByValue((int64)AccessMode))
1835 Вызывает JsonObject->SetStringField(TEXT("Presence"), StaticEnum<EMassFragmentPresence>()->GetNameStringByValue((int64)Presence))
1837 Возвращает JsonObject
```

<a id="sym-1056521"></a>

## UE::MassDebugger::FFragmentEntry::DeserializeFromJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1840 · function

```
bool UE::MassDebugger::FFragmentEntry::DeserializeFromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 1840–1906

```
1842 Если (!JsonObject.IsValid())
1844   Возвращает false
1846 Объявляет — FString StructPath = JsonObject->GetStringField(TEXT("StructType"));
1847 Если (StructPath.IsEmpty())
1849   Возвращает false
1857 Объявляет — const FCoreRedirectObjectName OldName(StructPath);
1858 Объявляет — const FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName( ECoreRedirectFlags::Type_Struct, OldName, ECoreRedirectMatchFlags::AllowPartialMatch);
1860 Если (OldName != NewName)
1862   Записывает в StructPath значение NewName.ToString()
1868 Если (!FPackageName::IsValidObjectPath(StructPath))
1870   Вызывает UE_LOGF(LogMass, Warning, "Mass Debugger: invalid struct path '%ls' - entry skipped.", *StructPath)
1871   Возвращает false
1876 Объявляет — UScriptStruct* const Found = LoadObject<UScriptStruct>(nullptr, *StructPath);
1877 Если (Found == nullptr)
1879   Вызывает UE_LOGF(LogMass, Warning, "Mass Debugger: cannot resolve struct type '%ls' - entry skipped.", *StructPath)
1880   Возвращает false
1883 Объявляет — const FString AccessStr = JsonObject->GetStringField(TEXT("AccessMode"));
1884 Объявляет — UEnum* AccessEnum = StaticEnum<EMassFragmentAccess>();
1885 Объявляет — const int64 AccessVal = AccessEnum->GetValueByNameString(AccessStr);
1886 Если (AccessVal == INDEX_NONE)
1888   Вызывает UE_LOGF(LogMass, Warning, "Mass Debugger: cannot resolve AccessMode '%ls' for type '%ls' - entry skipped.", *AccessStr, *StructPath)
1889   Возвращает false
1892 Объявляет — const FString PresenceStr = JsonObject->GetStringField(TEXT("Presence"));
1893 Объявляет — UEnum* PresenceEnum = StaticEnum<EMassFragmentPresence>();
1894 Объявляет — const int64 PresenceVal = PresenceEnum->GetValueByNameString(PresenceStr);
1895 Если (PresenceVal == INDEX_NONE)
1897   Вызывает UE_LOGF(LogMass, Warning, "Mass Debugger: cannot resolve Presence '%ls' for type '%ls' - entry skipped.", *PresenceStr, *StructPath)
1898   Возвращает false
1901 Записывает в StructType значение Found
1902 Записывает в AccessMode значение (EMassFragmentAccess)AccessVal
1903 Записывает в Presence значение (EMassFragmentPresence)PresenceVal
1905 Возвращает true
```

<a id="sym-1056522"></a>

## UE::MassDebugger::FFragmentEntry::DeserializeFromJsonString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1908 · function

```
bool UE::MassDebugger::FFragmentEntry::DeserializeFromJsonString(const FString & JsonString)
```

AST · строки 1908–1919

```
1910 Объявляет — TSharedPtr<FJsonObject> JsonObject;
1911 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
1913 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
1915   Возвращает false
1918 Возвращает DeserializeFromJson(JsonObject)
```

<a id="sym-1056523"></a>

## UE::MassDebugger::FEditableQuery::SerializeToJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1921 · function

```
TSharedPtr<FJsonObject> UE::MassDebugger::FEditableQuery::SerializeToJson() const
```

AST · строки 1921–1957

```
1923 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1924 Вызывает JsonObject->SetStringField(TEXT("Name"), Name)
1926 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonFragments;
1927 Вызывает JsonFragments.Reserve(FragmentRequirements.Num())
1928 Перебор — for (const TSharedPtr<FFragmentEntry>& Entry : FragmentRequirements)
1930   Если (!Entry.IsValid())
1932     Переходит к следующей итерации — continue;
1934   Если (TSharedPtr<FJsonObject> EntryJson = Entry->SerializeToJson())
1936     Вызывает JsonFragments.Add(MakeShared<FJsonValueObject>(MoveTemp(EntryJson)))
1939 Вызывает JsonObject->SetArrayField(TEXT("FragmentRequirements"), MoveTemp(JsonFragments))
1941 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonTags;
1942 Вызывает JsonTags.Reserve(TagRequirements.Num())
1943 Перебор — for (const TSharedPtr<FFragmentEntry>& Entry : TagRequirements)
1945   Если (!Entry.IsValid())
1947     Переходит к следующей итерации — continue;
1949   Если (TSharedPtr<FJsonObject> EntryJson = Entry->SerializeToJson())
1951     Вызывает JsonTags.Add(MakeShared<FJsonValueObject>(MoveTemp(EntryJson)))
1954 Вызывает JsonObject->SetArrayField(TEXT("TagRequirements"), MoveTemp(JsonTags))
1956 Возвращает JsonObject
```

<a id="sym-1056524"></a>

## UE::MassDebugger::FEditableQuery::DeserializeFromJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 1959 · function

```
bool UE::MassDebugger::FEditableQuery::DeserializeFromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 1959–2011

```
1961 Если (!JsonObject.IsValid())
1963   Возвращает false
1966 Если (JsonObject->HasField(TEXT("Name")))
1968   Записывает в Name значение JsonObject->GetStringField(TEXT("Name"))
1971 Вызывает FragmentRequirements.Reset()
1972 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonFragments = nullptr;
1973 Если (JsonObject->TryGetArrayField(TEXT("FragmentRequirements"), JsonFragments))
1975   Перебор — for (const TSharedPtr<FJsonValue>& Val : *JsonFragments)
1977     Если (TSharedPtr<FJsonObject> Obj = Val->AsObject())
1979       Объявляет — TSharedPtr<FFragmentEntry> Entry = MakeShared<FFragmentEntry>();
1980       Если (!Entry->DeserializeFromJson(Obj))
1983         Переходит к следующей итерации — continue;
1985       Записывает в Entry->bShowAccessMode значение true
1986       Вызывает FragmentRequirements.Add(MoveTemp(Entry))
1991 Вызывает TagRequirements.Reset()
1992 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonTags = nullptr;
1993 Если (JsonObject->TryGetArrayField(TEXT("TagRequirements"), JsonTags))
1995   Перебор — for (const TSharedPtr<FJsonValue>& Val : *JsonTags)
1997     Если (TSharedPtr<FJsonObject> Obj = Val->AsObject())
1999       Объявляет — TSharedPtr<FFragmentEntry> Entry = MakeShared<FFragmentEntry>();
2000       Если (!Entry->DeserializeFromJson(Obj))
2002         Переходит к следующей итерации — continue;
2004       Записывает в Entry->bShowAccessMode значение false
2005       Вызывает TagRequirements.Add(MoveTemp(Entry))
2010 Возвращает true
```

<a id="sym-1056525"></a>

## UE::MassDebugger::FEditableQuery::DeserializeFromJsonString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.cpp, строка 2013 · function

```
bool UE::MassDebugger::FEditableQuery::DeserializeFromJsonString(const FString & JsonString)
```

AST · строки 2013–2024

```
2015 Объявляет — TSharedPtr<FJsonObject> JsonObject;
2016 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
2018 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
2020   Возвращает DeserializeFromJson(JsonObject)
2023 Возвращает false
```

<a id="sym-1056526"></a>

## UE::MassDebugger::FFragmentEntry::SerializeToJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 32 · prototype

```
TSharedPtr<FJsonObject> UE::MassDebugger::FFragmentEntry::SerializeToJson() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056520)

Комментарий исходника

```
Convert this struct to a Json object
```

<a id="sym-1056527"></a>

## UE::MassDebugger::FFragmentEntry::DeserializeFromJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 35 · prototype

```
bool UE::MassDebugger::FFragmentEntry::DeserializeFromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056521)

Комментарий исходника

```
Populate this struct from a Json object created with the above Serialize method
```

<a id="sym-1056528"></a>

## UE::MassDebugger::FFragmentEntry::DeserializeFromJsonString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 38 · prototype

```
bool UE::MassDebugger::FFragmentEntry::DeserializeFromJsonString(const FString & JsonString)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056522)

Комментарий исходника

```
Parse Json string then serialize from that (paste)
```

<a id="sym-1056529"></a>

## UE::MassDebugger::FEditableQuery::SerializeToJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 60 · prototype

```
TSharedPtr<FJsonObject> UE::MassDebugger::FEditableQuery::SerializeToJson() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056523)

Комментарий исходника

```
Convert this entire object and it FragmentEntry arrays to Json
Used to save user queries created in the debugger UI
```

<a id="sym-1056530"></a>

## UE::MassDebugger::FEditableQuery::DeserializeFromJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 66 · prototype

```
bool UE::MassDebugger::FEditableQuery::DeserializeFromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056524)

Комментарий исходника

```
Deserialize Json object hierarchy and populate this struct
Used to load saved user queries when opening the debugger
```

<a id="sym-1056531"></a>

## UE::MassDebugger::FEditableQuery::DeserializeFromJsonString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 72 · prototype

```
bool UE::MassDebugger::FEditableQuery::DeserializeFromJsonString(const FString & JsonString)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056525)

Комментарий исходника

```
Parse the Json string then deserialize
Used to paste queries in the debugger
```

<a id="sym-1056532"></a>

## UE::MassDebugger::FEditableQuery::InitFromEntityQuery

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 78 · prototype

```
void UE::MassDebugger::FEditableQuery::InitFromEntityQuery(const FMassEntityQuery & InQuery,FMassDebuggerModel & DebuggerModel)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056518)

Комментарий исходника

```
Create an editable query from a runtime query struct
Used to view/edit and use runtime queries (e.g. on a Processor) in the editor
```

<a id="sym-1056533"></a>

## UE::MassDebugger::FEditableQuery::BuildEntityQuery

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 93 · prototype

```
FMassEntityQuery UE::MassDebugger::FEditableQuery::BuildEntityQuery(const TSharedRef<FMassEntityManager> EntityManager)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056519)

Комментарий исходника

```
Create a usable runtime query from this editable query
Used by the debugger to manually run entity queries or for breakpoints
```

<a id="sym-1056534"></a>

## FMassDebuggerQueryData::FMassDebuggerQueryData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 125 · prototype

```
FMassDebuggerQueryData::FMassDebuggerQueryData(const FMassEntityQuery & Query,const FText & InLabel)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056443)

<a id="sym-1056535"></a>

## FMassDebuggerQueryData::FMassDebuggerQueryData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 126 · prototype

```
FMassDebuggerQueryData::FMassDebuggerQueryData(const FMassSubsystemRequirements & SubsystemRequirements,const FText & InLabel)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056444)

<a id="sym-1056536"></a>

## FMassDebuggerQueryData::GetTotalBitsUsedCount

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 134 · prototype

```
int32 FMassDebuggerQueryData::GetTotalBitsUsedCount()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056445)

<a id="sym-1056537"></a>

## FMassDebuggerQueryData::IsEmpty

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 135 · prototype

```
bool FMassDebuggerQueryData::IsEmpty() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056446)

<a id="sym-1056538"></a>

## FMassDebuggerArchetypeData::FMassDebuggerArchetypeData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 140 · prototype

```
FMassDebuggerArchetypeData::FMassDebuggerArchetypeData(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056450)

<a id="sym-1056539"></a>

## FMassDebuggerArchetypeData::GetTotalBitsUsedCount

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 178 · prototype

```
int32 FMassDebuggerArchetypeData::GetTotalBitsUsedCount() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056451)

<a id="sym-1056540"></a>

## FMassDebuggerProcessorData::FMassDebuggerProcessorData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 183 · prototype

```
FMassDebuggerProcessorData::FMassDebuggerProcessorData(const UMassProcessor & InProcessor)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056447)

<a id="sym-1056541"></a>

## FMassDebuggerProcessorData::FMassDebuggerProcessorData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 184 · prototype

```
FMassDebuggerProcessorData::FMassDebuggerProcessorData(const FMassEntityManager & InEntityManager,const UMassProcessor & InProcessor,const TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & InTransientArchetypesMap)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056448)

<a id="sym-1056542"></a>

## FMassDebuggerProcessorData::SetProcessor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 187 · prototype

```
void FMassDebuggerProcessorData::SetProcessor(const UMassProcessor & InProcessor)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056449)

<a id="sym-1056543"></a>

## FMassDebuggerFragmentData::FMassDebuggerFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 207 · prototype

```
FMassDebuggerFragmentData::FMassDebuggerFragmentData(TNotNull<const UScriptStruct * > InFragment)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056452)

<a id="sym-1056544"></a>

## FMassDebuggerFragmentData::operator ==

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 209 · function

```
bool FMassDebuggerFragmentData::operator ==(const FMassDebuggerFragmentData & Other) const
```

Результат определяет оператор == для левого операнда Fragment и правого операнда Other.Fragment.

AST · строки 209–212

```
211 Возвращает Fragment == Other.Fragment
```

<a id="sym-1056545"></a>

## GetTypeHash

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 214 · function

```
uint32 GetTypeHash(const FMassDebuggerFragmentData & Item)
```

Возвращает результат GetTypeHash с аргументами Item.Fragment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает GetTypeHash(Item.Fragment)
```

<a id="sym-1056546"></a>

## FMassDebuggerBreakpointData::FMassDebuggerBreakpointData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 230 · prototype

```
FMassDebuggerBreakpointData::FMassDebuggerBreakpointData()
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1056547"></a>

## FMassDebuggerBreakpointData::FMassDebuggerBreakpointData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 231 · prototype

```
FMassDebuggerBreakpointData::FMassDebuggerBreakpointData(const UE::Mass::Debug::FBreakpoint & InBreakpoint,FMassDebuggerModel & Model)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056485)

<a id="sym-1056548"></a>

## FMassDebuggerBreakpointData::ReconcileDataFromNames

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 232 · prototype

```
void FMassDebuggerBreakpointData::ReconcileDataFromNames(FMassDebuggerModel & Model)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056486)

<a id="sym-1056549"></a>

## FMassDebuggerBreakpointData::ReconcileDataFromEngineBreakpoint

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 233 · prototype

```
void FMassDebuggerBreakpointData::ReconcileDataFromEngineBreakpoint(FMassDebuggerModel & Model)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056487)

<a id="sym-1056550"></a>

## FMassDebuggerBreakpointData::ApplyToEngine

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 234 · prototype

```
void FMassDebuggerBreakpointData::ApplyToEngine(FMassDebuggerModel & Model,bool bRefreshEngineBreakpoints=true)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056488)

<a id="sym-1056551"></a>

## FMassDebuggerBreakpointData::SerializeToJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 236 · prototype

```
TSharedPtr<FJsonObject> FMassDebuggerBreakpointData::SerializeToJson() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056489)

<a id="sym-1056552"></a>

## FMassDebuggerBreakpointData::DeserializeFromJson

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 237 · prototype

```
bool FMassDebuggerBreakpointData::DeserializeFromJson(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056490)

<a id="sym-1056553"></a>

## FMassDebuggerBreakpointData::DeserializeFromJsonString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 238 · prototype

```
bool FMassDebuggerBreakpointData::DeserializeFromJsonString(const FString & JsonString)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056491)

<a id="sym-1056554"></a>

## FMassDebuggerProcessingGraphNode::FMassDebuggerProcessingGraphNode

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 250 · prototype

```
FMassDebuggerProcessingGraphNode::FMassDebuggerProcessingGraphNode(const TSharedPtr<FMassDebuggerProcessorData> & InProcessorData,const UMassCompositeProcessor::FDependencyNode & InProcessorNode=UMassCompositeProcessor::FDependencyNode ())
```

[Разбор связанной реализации](symbols-1057.md#sym-1056453)

<a id="sym-1056555"></a>

## FMassDebuggerProcessingGraphNode::GetLabel

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 252 · prototype

```
FText FMassDebuggerProcessingGraphNode::GetLabel() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056454)

<a id="sym-1056556"></a>

## FMassDebuggerProcessingGraph::FMassDebuggerProcessingGraph

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 262 · prototype

```
FMassDebuggerProcessingGraph::FMassDebuggerProcessingGraph(const FMassDebuggerModel & DebuggerModel,TNotNull<const UMassCompositeProcessor * > InGraphOwner)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056455)

<a id="sym-1056557"></a>

## FMassDebuggerEnvironment::FMassDebuggerEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 272 · prototype

```
FMassDebuggerEnvironment::FMassDebuggerEnvironment(const TSharedRef<const FMassEntityManager> & InEntityManager)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056456)

<a id="sym-1056558"></a>

## FMassDebuggerEnvironment::operator ==

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 274 · function

```
bool FMassDebuggerEnvironment::operator ==(const FMassDebuggerEnvironment & Other) const
```

Результат определяет оператор == для левого операнда EntityManager и правого операнда Other.EntityManager.

AST · строки 274–274

```
274 Возвращает EntityManager == Other.EntityManager
```

<a id="sym-1056559"></a>

## FMassDebuggerEnvironment::GetDisplayName

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 276 · prototype

```
FString FMassDebuggerEnvironment::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056440)

<a id="sym-1056560"></a>

## FMassDebuggerEnvironment::GetEntityManager

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 277 · prototype

```
TSharedPtr<const FMassEntityManager> FMassDebuggerEnvironment::GetEntityManager() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056441)

<a id="sym-1056561"></a>

## FMassDebuggerEnvironment::GetMutableEntityManager

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 278 · prototype

```
TSharedPtr<FMassEntityManager> FMassDebuggerEnvironment::GetMutableEntityManager() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056442)

<a id="sym-1056562"></a>

## FMassDebuggerEnvironment::IsWorldValid

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 279 · function

```
bool FMassDebuggerEnvironment::IsWorldValid() const
```

Возвращает результат World.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает World.IsValid()
```

<a id="sym-1056563"></a>

## FMassDebuggerEnvironment::NeedsValidWorld

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 280 · function

```
bool FMassDebuggerEnvironment::NeedsValidWorld() const
```

AST · строки 280–280

```
280 Возвращает bNeedsValidWorld
```

<a id="sym-1056564"></a>

## FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 291 · prototype

```
FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE(FOnRefresh)
```

Явное объявление · строки 291–291

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRefresh). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1056565"></a>

## FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 292 · prototype

```
FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnProcessorsSelected,TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>>,ESelectInfo::Type)
```

Явное объявление · строки 292–292

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessorsSelected,TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>>,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1056566"></a>

## FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 293 · prototype

```
FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnArchetypesSelected,TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>>,ESelectInfo::Type)
```

Явное объявление · строки 293–293

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnArchetypesSelected,TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>>,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1056567"></a>

## FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 294 · prototype

```
FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFragmentSelected,FName FragmentName)
```

Явное объявление · строки 294–294

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFragmentSelected,FName FragmentName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1056568"></a>

## FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 295 · prototype

```
FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE(FOnQueriesChanged)
```

Явное объявление · строки 295–295

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueriesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1056569"></a>

## FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 296 · prototype

```
FMassDebuggerModel::DECLARE_MULTICAST_DELEGATE(FOnBreakpointsChanged)
```

Явное объявление · строки 296–296

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBreakpointsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1056570"></a>

## FMassDebuggerModel::FMassDebuggerModel

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 298 · prototype

```
FMassDebuggerModel::FMassDebuggerModel()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056457)

<a id="sym-1056571"></a>

## FMassDebuggerModel::~FMassDebuggerModel

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 299 · prototype

```
FMassDebuggerModel::~FMassDebuggerModel()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056458)

<a id="sym-1056572"></a>

## FMassDebuggerModel::SetEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 301 · prototype

```
void FMassDebuggerModel::SetEnvironment(const TSharedPtr<FMassDebuggerEnvironment> & Item)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056459)

<a id="sym-1056573"></a>

## FMassDebuggerModel::RefreshAll

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 303 · prototype

```
void FMassDebuggerModel::RefreshAll()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056460)

<a id="sym-1056574"></a>

## FMassDebuggerModel::LoadQueriesFromDisk

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 305 · prototype

```
void FMassDebuggerModel::LoadQueriesFromDisk()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056516)

<a id="sym-1056575"></a>

## FMassDebuggerModel::SelectProcessor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 307 · prototype

```
void FMassDebuggerModel::SelectProcessor(TSharedPtr<FMassDebuggerProcessorData> & Processor)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056461)

<a id="sym-1056576"></a>

## FMassDebuggerModel::SelectProcessors

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 308 · prototype

```
void FMassDebuggerModel::SelectProcessors(TArrayView<TSharedPtr<FMassDebuggerProcessorData>> Processors,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056462)

<a id="sym-1056577"></a>

## FMassDebuggerModel::ClearProcessorSelection

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 309 · prototype

```
void FMassDebuggerModel::ClearProcessorSelection()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056463)

<a id="sym-1056578"></a>

## FMassDebuggerModel::SelectArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 311 · prototype

```
void FMassDebuggerModel::SelectArchetypes(TArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056464)

<a id="sym-1056579"></a>

## FMassDebuggerModel::ClearArchetypeSelection

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 312 · prototype

```
void FMassDebuggerModel::ClearArchetypeSelection()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056465)

<a id="sym-1056580"></a>

## FMassDebuggerModel::IsCurrentEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 314 · function

```
bool FMassDebuggerModel::IsCurrentEnvironment(const FMassDebuggerEnvironment & InEnvironment) const
```

AST · строки 314–314

```
314 Возвращает Environment && *Environment.Get() == InEnvironment
```

<a id="sym-1056581"></a>

## FMassDebuggerModel::IsCurrentEnvironmentValid

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 315 · function

```
bool FMassDebuggerModel::IsCurrentEnvironmentValid() const
```

AST · строки 315–315

```
315 Возвращает Environment && Environment->EntityManager.IsValid()
```

<a id="sym-1056582"></a>

## FMassDebuggerModel::HasEnvironmentSelected

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 316 · function

```
bool FMassDebuggerModel::HasEnvironmentSelected() const
```

AST · строки 316–316

```
316 Возвращает static_cast<bool>(Environment)
```

<a id="sym-1056583"></a>

## FMassDebuggerModel::CacheArchetypesData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 318 · prototype

```
void FMassDebuggerModel::CacheArchetypesData(TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & OutTransientArchetypesMap)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056476)

<a id="sym-1056584"></a>

## FMassDebuggerModel::CacheProcessorsData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 319 · prototype

```
void FMassDebuggerModel::CacheProcessorsData(const TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & InTransientArchetypesMap,TArray<TNotNull<const UMassCompositeProcessor * >> & OutCompositeProcessors)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056466)

<a id="sym-1056585"></a>

## FMassDebuggerModel::CacheProcessingGraphs

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 320 · prototype

```
void FMassDebuggerModel::CacheProcessingGraphs(TConstArrayView<TNotNull<const UMassCompositeProcessor * >> InCompositeProcessors)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056468)

<a id="sym-1056586"></a>

## FMassDebuggerModel::CacheFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 322 · prototype

```
void FMassDebuggerModel::CacheFragmentData(TArray<TSharedPtr<FMassDebuggerFragmentData>> & OutData,const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> & FragmentTypes,bool bAppend)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056469)

<a id="sym-1056587"></a>

## FMassDebuggerModel::CacheFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 327 · prototype

```
void FMassDebuggerModel::CacheFragmentData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056473)

<a id="sym-1056588"></a>

## FMassDebuggerModel::FindFragmentData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 328 · prototype

```
TSharedPtr<FMassDebuggerFragmentData> FMassDebuggerModel::FindFragmentData(const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056474)

<a id="sym-1056589"></a>

## FMassDebuggerModel::CacheTagData

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 330 · prototype

```
void FMassDebuggerModel::CacheTagData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056475)

<a id="sym-1056590"></a>

## FMassDebuggerModel::LoadBreakpointsFromDisk

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 332 · prototype

```
void FMassDebuggerModel::LoadBreakpointsFromDisk()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056477)

<a id="sym-1056591"></a>

## FMassDebuggerModel::SaveBreakpointsToDisk

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 333 · prototype

```
void FMassDebuggerModel::SaveBreakpointsToDisk()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056478)

<a id="sym-1056592"></a>

## FMassDebuggerModel::CreateBreakpoint

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 334 · prototype

```
void FMassDebuggerModel::CreateBreakpoint()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056479)

<a id="sym-1056593"></a>

## FMassDebuggerModel::CreateBreakpointFromString

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 335 · prototype

```
void FMassDebuggerModel::CreateBreakpointFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056480)

<a id="sym-1056594"></a>

## FMassDebuggerModel::ApplyBreakpointsToCurrentEnvironment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 336 · prototype

```
void FMassDebuggerModel::ApplyBreakpointsToCurrentEnvironment()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056481)

<a id="sym-1056595"></a>

## FMassDebuggerModel::ReconcileAllBreakpoints

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 337 · prototype

```
void FMassDebuggerModel::ReconcileAllBreakpoints()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056482)

<a id="sym-1056596"></a>

## FMassDebuggerModel::RemoveAllBreakpoints

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 338 · prototype

```
void FMassDebuggerModel::RemoveAllBreakpoints()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056483)

<a id="sym-1056597"></a>

## FMassDebuggerModel::RemoveBreakpoint

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 339 · prototype

```
void FMassDebuggerModel::RemoveBreakpoint(UE::Mass::Debug::FBreakpointHandle Handle)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056484)

<a id="sym-1056598"></a>

## FMassDebuggerModel::MinDistanceToSelectedArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 341 · prototype

```
float FMassDebuggerModel::MinDistanceToSelectedArchetypes(const TSharedPtr<FMassDebuggerArchetypeData> & InArchetypeData) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056492)

<a id="sym-1056599"></a>

## FMassDebuggerModel::GetDisplayName

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 343 · prototype

```
FText FMassDebuggerModel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056494)

<a id="sym-1056600"></a>

## FMassDebuggerModel::MarkAsStale

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 345 · prototype

```
void FMassDebuggerModel::MarkAsStale()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056495)

<a id="sym-1056601"></a>

## FMassDebuggerModel::IsStale

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 346 · prototype

```
bool FMassDebuggerModel::IsStale() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056496)

<a id="sym-1056602"></a>

## FMassDebuggerModel::GetProcessorDataChecked

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 348 · prototype

```
const TSharedPtr<FMassDebuggerProcessorData> & FMassDebuggerModel::GetProcessorDataChecked(const UMassProcessor & Processor) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056497)

<a id="sym-1056603"></a>

## FMassDebuggerModel::RegisterEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 350 · prototype

```
void FMassDebuggerModel::RegisterEntitiesView(TSharedRef<SMassEntitiesView> EntitiesView,int32 Index)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056499)

<a id="sym-1056604"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 353 · prototype

```
void FMassDebuggerModel::ShowEntitiesView(int Index,FMassArchetypeHandle ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056500)

<a id="sym-1056605"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 354 · prototype

```
void FMassDebuggerModel::ShowEntitiesView(int Index,TArray<FMassEntityHandle> EntitieHandles)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056501)

<a id="sym-1056606"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 355 · prototype

```
void FMassDebuggerModel::ShowEntitiesView(int Index,FMassEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056502)

<a id="sym-1056607"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 356 · prototype

```
void FMassDebuggerModel::ShowEntitiesView(int Index,TConstArrayView<FMassEntityQuery * > InQueries)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056503)

<a id="sym-1056608"></a>

## FMassDebuggerModel::ResetEntitiesViews

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 357 · prototype

```
void FMassDebuggerModel::ResetEntitiesViews()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056505)

<a id="sym-1056609"></a>

## FMassDebuggerModel::ShowEntitiesView

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 358 · prototype

```
TWeakPtr<SMassEntitiesView> FMassDebuggerModel::ShowEntitiesView(int32 Index)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056504)

<a id="sym-1056610"></a>

## FMassDebuggerModel::RegisterQueryEditor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 360 · prototype

```
void FMassDebuggerModel::RegisterQueryEditor(TSharedRef<UE::MassDebugger::SQueryEditorView> InQueryEditorView)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056506)

<a id="sym-1056611"></a>

## FMassDebuggerModel::ShowQueryInEditor

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 361 · prototype

```
void FMassDebuggerModel::ShowQueryInEditor(const FMassEntityQuery & InQuery,const FString & InQueryName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056507)

<a id="sym-1056612"></a>

## FMassDebuggerModel::RefreshQueries

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 362 · prototype

```
void FMassDebuggerModel::RefreshQueries()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056517)

<a id="sym-1056613"></a>

## FMassDebuggerModel::StoreArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 365 · prototype

```
void FMassDebuggerModel::StoreArchetypes(const FMassEntityManager & EntityManager,TMap<FMassArchetypeHandle,TSharedPtr<FMassDebuggerArchetypeData>> & OutTransientArchetypesMap)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056493)

<a id="sym-1056614"></a>

## FMassDebuggerModel::ResetSelectedArchetypes

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 367 · prototype

```
void FMassDebuggerModel::ResetSelectedArchetypes()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056508)

<a id="sym-1056615"></a>

## FMassDebuggerModel::ResetSelectedProcessors

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 368 · prototype

```
void FMassDebuggerModel::ResetSelectedProcessors()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056509)

<a id="sym-1056616"></a>

## FMassDebuggerModel::OnEntitySelected

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 370 · prototype

```
void FMassDebuggerModel::OnEntitySelected(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056510)

<a id="sym-1056617"></a>

## FMassDebuggerModel::OnBreakpointsChanged

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 371 · prototype

```
void FMassDebuggerModel::OnBreakpointsChanged()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056512)

<a id="sym-1056618"></a>

## FMassDebuggerModel::FProcessorCollection::FProcessorCollection

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 388 · function

```
FMassDebuggerModel::FProcessorCollection::FProcessorCollection(FName InLabel=FName ())
```

AST · строки 388–391

```
389 Инициализирует — : Label(InLabel)
390 Пустое тело функции.
```

<a id="sym-1056619"></a>

## FMassDebuggerModel::SelectFragment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 426 · prototype

```
void FMassDebuggerModel::SelectFragment(FName InFragementName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056514)

<a id="sym-1056620"></a>

## FMassDebuggerModel::GetSelectedFragment

Source/Editor/MassEntityDebugger/Private/MassDebuggerModel.h, строка 427 · prototype

```
FName FMassDebuggerModel::GetSelectedFragment()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056515)

<a id="sym-1056621"></a>

## FMassDebuggerModule::StartupModule

Source/Editor/MassEntityDebugger/Private/MassDebuggerModule.cpp, строка 22 · prototype

```
void FMassDebuggerModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1056622"></a>

## FMassDebuggerModule::SpawnTab

Source/Editor/MassEntityDebugger/Private/MassDebuggerModule.cpp, строка 25 · prototype

```
TSharedRef<SDockTab> FMassDebuggerModule::SpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056624)

<a id="sym-1056623"></a>

## IMPLEMENT_MODULE

Source/Editor/MassEntityDebugger/Private/MassDebuggerModule.cpp, строка 28 · function

```
IMPLEMENT_MODULE(FMassDebuggerModule,MassEntityDebugger)
```

Границы Ctags · строки 28–47

```
34 Вызывает FMassDebuggerStyle::Initialize()
35 Вызывает FMassDebuggerCommands::Register()
38 Вызывает IModularFeatures::Get().RegisterModularFeature(MassDebugTabName, this)
40 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( MassDebugTabName, FOnSpawnTab::CreateRaw(this, &FMassDebuggerModule::SpawnTab)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetDisplayName(NSLOCTEXT("MassDebuggerApp", "TabTitle", "Mass Debugger")) .SetTooltipText(NSLOCTEXT("MassDebuggerApp", "TooltipText", "Opens Mass Debugger tool.")) .SetIcon(FSlateIcon(FMassDebuggerStyle::GetStyleSetName(), "MassDebuggerApp.TabIcon"))
```

<a id="sym-1056624"></a>

## FMassDebuggerModule::SpawnTab

Source/Editor/MassEntityDebugger/Private/MassDebuggerModule.cpp, строка 49 · function

```
TSharedRef<SDockTab> FMassDebuggerModule::SpawnTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 49–61

```
51 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SMassDebuggerTab) .TabRole(ETabRole::NomadTab);
54 Объявляет — TSharedPtr<SWidget> TabContent;
56 Записывает в TabContent значение SNew(SMassDebugger, MajorTab, SpawnTabArgs.GetOwnerWindow())
58 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
60 Возвращает MajorTab
```

<a id="sym-1056625"></a>

## UE::Mass::Debug::Private::__anon97e1bc7a0102

Source/Editor/MassEntityDebugger/Private/MassDebuggerModule.cpp, строка 69 · function

```
UE::Mass::Debug::Private::__anon97e1bc7a0102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(MassDebugTabName)
```

<a id="sym-1056626"></a>

## FMassDebuggerStyleSet::InContent

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.cpp, строка 20 · function

```
FString FMassDebuggerStyleSet::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 20–24

```
22 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MassEntity"))->GetContentDir() / TEXT("Slate");
23 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-1056627"></a>

## FMassDebuggerStyleSet::FMassDebuggerStyleSet

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.cpp, строка 26 · function

```
FMassDebuggerStyleSet::FMassDebuggerStyleSet(const FName & InStyleSetName)
```

AST · строки 26–64

```
27 Инициализирует — : FSlateStyleSet(InStyleSetName)
29 Объявляет — const FVector2f Icon16x16(16.0f, 16.0f);
31 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
32 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
34 Вызывает Set("MassDebuggerApp.TabIcon", new IMAGE_BRUSH_SVG("Starship/Common/Debug", Icon16x16))
36 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
38 Объявляет — const FSlateFontInfo LargeFont(DEFAULT_FONT("Bold", 50));
40 Объявляет — FTextBlockStyle StateTitle = FTextBlockStyle(NormalText) .SetFont(LargeFont) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f, 0.9f));
43 Вызывает Set("MassDebug.Font.Large", StateTitle)
45 Вызывает Set("MassDebug.Fragment", new CORE_BOX_BRUSH("Common/LightGroupBorder", FMargin(4.0f / 16.0f), FLinearColor(.2f, .2f, .9f)))
46 Вызывает Set("MassDebug.Fragment.Added", new CORE_BOX_BRUSH("Common/LightGroupBorder", FMargin(4.0f / 16.0f), FLinearColor(.2f, .2f, .9f)))
47 Вызывает Set("MassDebug.Fragment.Removed", new CORE_BOX_BRUSH("Common/LightGroupBorder", FMargin(4.0f / 16.0f), FLinearColor(.9f, .2f, .2f)))
48 Вызывает Set("MassDebug.Fragment.ReadOnly", new CORE_BOX_BRUSH("Common/LightGroupBorder", FMargin(4.0f / 16.0f), FLinearColor(.5f, .5f, .5f)))
49 Вызывает Set("MassDebug.Fragment.ReadWrite", new CORE_BOX_BRUSH("Common/LightGroupBorder", FMargin(4.0f / 16.0f), FLinearColor(0.f, .7f, 0.f)))
51 Вызывает Set("MassDebug.Processor", new FSlateRoundedBoxBrush(FLinearColor::Gray, 10.0f))
52 Вызывает Set("MassDebug.Processor.AccessRequired", new FSlateRoundedBoxBrush(FLinearColor::Blue, 10.0f))
53 Вызывает Set("MassDebug.Processor.AccessRead", new FSlateRoundedBoxBrush(FLinearColor::Green, 10.0f))
54 Вызывает Set("MassDebug.Processor.AccessWrite", new FSlateRoundedBoxBrush(FLinearColor::Red, 10.0f))
55 Вызывает Set("MassDebug.Processor.AccessBlock", new FSlateRoundedBoxBrush(FLinearColor::Gray * 0.25f, 10.0f))
57 Вызывает Set("MassDebug.Processor.InnerBackground", new FSlateRoundedBoxBrush(FLinearColor::Black.CopyWithNewOpacity(0.75f), 10.0f))
59 Вызывает Set("MassDebug.Label.Background", new FSlateRoundedBoxBrush(FStyleColors::Foreground, 4.0f))
61 Вызывает Set("MassDebug.Label.Text", FTextBlockStyle(NormalText) .SetFont(FSlateFontInfo(DEFAULT_FONT("Bold", 7))) .SetColorAndOpacity(FStyleColors::Background))
```

<a id="sym-1056628"></a>

## FMassDebuggerStyle::Initialize

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.cpp, строка 71 · function

```
void FMassDebuggerStyle::Initialize()
```

AST · строки 71–81

```
73 Если (StyleSet.IsValid())
75   Завершает вызов без значения
78 Записывает в StyleSet значение MakeShared<FMassDebuggerStyleSet>(GetStyleSetName())
80 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-1056629"></a>

## FMassDebuggerStyle::Shutdown

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.cpp, строка 83 · function

```
void FMassDebuggerStyle::Shutdown()
```

AST · строки 83–91

```
85 Если (StyleSet.IsValid())
87   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
88   Вызывает ensure(StyleSet.IsUnique())
89   Вызывает StyleSet.Reset()
```

<a id="sym-1056630"></a>

## FMassDebuggerStyle::GetStyleSetName

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.cpp, строка 93 · function

```
FName FMassDebuggerStyle::GetStyleSetName()
```

AST · строки 93–97

```
95 Объявляет — static FName StyleName("MassDebuggerStyle");
96 Возвращает StyleName
```

<a id="sym-1056631"></a>

## FMassDebuggerStyle::Initialize

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.h, строка 13 · prototype

```
UE_API void FMassDebuggerStyle::Initialize()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056628)

<a id="sym-1056632"></a>

## FMassDebuggerStyle::Shutdown

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.h, строка 14 · prototype

```
UE_API void FMassDebuggerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056629)

<a id="sym-1056633"></a>

## FMassDebuggerStyle::Get

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.h, строка 15 · function

```
ISlateStyle & FMassDebuggerStyle::Get()
```

Границы Ctags · строки 15–15

```
15 Возвращает *StyleSet.Get()
```

<a id="sym-1056634"></a>

## FMassDebuggerStyle::GetStyleSetName

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.h, строка 16 · prototype

```
UE_API FName FMassDebuggerStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056630)

<a id="sym-1056635"></a>

## FMassDebuggerStyle::GetBrush

Source/Editor/MassEntityDebugger/Private/MassDebuggerStyle.h, строка 18 · function

```
const FSlateBrush * FMassDebuggerStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-1056636"></a>

## SMassArchetype::Construct

Source/Editor/MassEntityDebugger/Private/SMassArchetype.cpp, строка 18 · function

```
void SMassArchetype::Construct(const FArguments & InArgs,TSharedPtr<FMassDebuggerArchetypeData> InArchetypeData,TSharedPtr<FMassDebuggerArchetypeData> InBaseArchetypeData,const EMassBitSetDiffPrune Prune,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 18–159

```
21 Если (!InArchetypeData)
23   Завершает вызов без значения
26 Записывает в ArchetypeData значение InArchetypeData
27 Записывает в DebuggerModel значение InDebuggerModel
29 Объявляет — const FMassDebuggerArchetypeData* BaseArchetypeDebugData = InBaseArchetypeData.Get();
30 Объявляет — const FMassDebuggerArchetypeData& ArchetypeDebugData = *InArchetypeData.Get();
32 Если (BaseArchetypeDebugData == &ArchetypeDebugData)
34   Записывает в BaseArchetypeDebugData значение nullptr
37 Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
38 Объявляет — const TArray<FText> LabelBits = { LOCTEXT("MassArchetypeLabel", "Archetype") , InArchetypeData->LabelLong };
43 Операция — Box->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(SButton) .Text(LOCTEXT("ShowEntities", "Show Entities")) .ContentPadding(4) .OnClicked(FOnClicked::CreateSP(this, &SMassArchetype::ShowEntities)) ]
53 Операция — Box->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(InArchetypeData->HashLabel) .Font(FCoreStyle::GetDefaultFontStyle("Mono", 9)) ]
62 Объявляет — FText ArchetypeDescription = FText::Format(LOCTEXT("ArchetypeDescription", "EntitiesCount: {0}\
		\nBytesPerEntity: {1}\
		\nEntitiesCountPerChunk: {2}\
		\nChunksCount: {3}\
		\nAllocated memory: {4}\
		\nWasted memory : {5} ({6}%)\
		\nSparseElements bookkeeping: {7}") , FText::AsNumber(ArchetypeDebugData.ArchetypeStats.EntitiesCount) , FText::AsMemory(ArchetypeDebugData.ArchetypeStats.BytesPerEntity) , FText::AsNumber(ArchetypeDebugData.ArchetypeStats.EntitiesCountPerChunk) , FText::AsNumber(ArchetypeDebugData.ArchetypeStats.ChunksCount) , FText::AsMemory(ArchetypeDebugData.ArchetypeStats.AllocatedSize) , FText::AsMemory(ArchetypeDebugData.ArchetypeStats.WastedEntityMemory) , FText::AsNumber((ArchetypeDebugData.ArchetypeStats.AllocatedSize != 0 ? static_cast<float>(ArchetypeDebugData.ArchetypeStats.WastedEntityMemory) * 100.f / ArchetypeDebugData.ArchetypeStats.AllocatedSize : 0.f)) , FText::AsMemory(ArchetypeDebugData.ArchetypeStats.SparseElementsBookkeepingSize) );
81 Операция — Box->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(ArchetypeDescription) ]
89 Если (ArchetypeDebugData.ArchetypeStats.EntitiesCountPerChunk != 0 && ArchetypeDebugData.ArchetypeStats.ChunksCount != 0)
91   Объявляет — const float AverageEntitiesPerChunkActual = float(ArchetypeDebugData.ArchetypeStats.EntitiesCount) / ArchetypeDebugData.ArchetypeStats.ChunksCount;
92   Объявляет — FText DerivedArchetypeDescription = FText::Format(LOCTEXT("ArchetypeDescriptionAux", "Actual average Entities per Chunk: {0}\nChunk occupancy: {1}") , FText::AsNumber(AverageEntitiesPerChunkActual) , FText::AsNumber(AverageEntitiesPerChunkActual / ArchetypeDebugData.ArchetypeStats.EntitiesCountPerChunk));
96   Операция — Box->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(DerivedArchetypeDescription) ]
105 Объявляет — const FMassArchetypeCompositionDescriptor& Composition = ArchetypeData->Composition;
106 Объявляет — const FSlateBrush* Brush = FMassDebuggerStyle::GetBrush("MassDebug.Fragment");
108 Если (BaseArchetypeDebugData != nullptr)
110   Объявляет — const FMassArchetypeCompositionDescriptor& ParentComposition = BaseArchetypeDebugData->Composition;
112   Вызывает UE::Mass::Debugger::UI::AddBitSetDiff(Box, ParentComposition.DebugGetFragments(), Composition.DebugGetFragments(), TEXT("Fragments"), Brush, Prune, InDebuggerModel)
113   Вызывает UE::Mass::Debugger::UI::AddBitSetDiff(Box, ParentComposition.DebugGetTags(), Composition.DebugGetTags(), TEXT("Tags"), Brush, Prune, InDebuggerModel)
114   Вызывает UE::Mass::Debugger::UI::AddBitSetDiff(Box, ParentComposition.DebugGetChunkFragments(), Composition.DebugGetChunkFragments(), TEXT("Chunk Fragments"), Brush, Prune, InDebuggerModel)
115   Вызывает UE::Mass::Debugger::UI::AddBitSetDiff(Box, ParentComposition.DebugGetSharedFragments(), Composition.DebugGetSharedFragments(), TEXT("Shared Fragments"), Brush, Prune, InDebuggerModel)
116   Вызывает UE::Mass::Debugger::UI::AddBitSetDiff(Box, ParentComposition.DebugGetConstSharedFragments(), Composition.DebugGetConstSharedFragments(), TEXT("Const Shared Fragments"), Brush, Prune, InDebuggerModel)
118 Иначе
120   Вызывает UE::Mass::Debugger::UI::AddBitSet(Box, Composition.DebugGetFragments(), TEXT("Fragments"), Brush, InDebuggerModel)
121   Вызывает UE::Mass::Debugger::UI::AddBitSet(Box, Composition.DebugGetTags(), TEXT("Tags"), Brush, InDebuggerModel)
122   Вызывает UE::Mass::Debugger::UI::AddBitSet(Box, Composition.DebugGetChunkFragments(), TEXT("Chunk Fragments"), Brush, InDebuggerModel)
123   Вызывает UE::Mass::Debugger::UI::AddBitSet(Box, Composition.DebugGetSharedFragments(), TEXT("Shared Fragments"), Brush, InDebuggerModel)
124   Вызывает UE::Mass::Debugger::UI::AddBitSet(Box, Composition.DebugGetConstSharedFragments(), TEXT("Const Shared Fragments"), Brush, InDebuggerModel)
127 Вызывает UE::Mass::Debugger::UI::AddBitSet(Box, ArchetypeData->SparseElementsBitset, TEXT("Sparse Elements"), Brush, InDebuggerModel)
129 Объявляет — TSharedRef<SVerticalBox> MainBox = SNew(SVerticalBox);
131 Операция — MainBox->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SRichTextBlock) .Text(FText::Join(FText::FromString(TEXT(": ")), LabelBits)) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "LargeText") ] ]
144 Операция — MainBox->AddSlot() .AutoHeight() .Padding(0, 4) [ Box ]
151 Операция — ChildSlot [ SNew(SBorder) .Padding(5.0f) [ MainBox ] ]
```

<a id="sym-1056637"></a>

## SMassArchetype::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassArchetype.cpp, строка 161 · function

```
FReply SMassArchetype::ShowEntities()
```

AST · строки 161–168

```
163 Если (DebuggerModel.IsValid() && ArchetypeData.IsValid())
165   Вызывает DebuggerModel->ShowEntitiesView(0, ArchetypeData->Handle)
167 Возвращает FReply::Handled()
```

<a id="sym-1056638"></a>

## SMassArchetype::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassArchetype.h, строка 15 · function

```
SMassArchetype::SLATE_BEGIN_ARGS(SMassArchetype)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1056639"></a>

## SMassArchetype::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassArchetype.h, строка 16 · prototype

```
SMassArchetype::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056640"></a>

## SMassArchetype::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassArchetype.h, строка 25 · prototype

```
FReply SMassArchetype::ShowEntities()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056637)

<a id="sym-1056641"></a>

## UE::Mass::Debugger::UI::Private::GetArchetypeDistanceColor

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 16 · function

```
FLinearColor UE::Mass::Debugger::UI::Private::GetArchetypeDistanceColor(float Distance)
```

AST · строки 16–23

```
18 Объявляет — const FLinearColor Foreground = FStyleColors::Foreground.GetSpecifiedColor();
19 Объявляет — const FLinearColor MinDistance = FMath::Lerp(Foreground, FLinearColor::Green, 0.75f);
20 Объявляет — const FLinearColor MaxDistance = FMath::Lerp(Foreground, FLinearColor::Red, 0.75f);
22 Возвращает FMath::Lerp(MinDistance, MaxDistance, Distance)
```

<a id="sym-1056642"></a>

## SMassArchetypeTableRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 39 · function

```
void SMassArchetypeTableRow::Construct(const FArguments & InArgs,const TSharedPtr<STableViewBase> & InOwnerTableView,const FMassDebuggerArchetypeDataPtr InEntryItem,const FMassDebuggerArchetypeDataPtr InBaseItem,TSharedPtr<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 39–45

```
41 Записывает в Item значение InEntryItem
42 Записывает в DebuggerModel значение InDebuggerModel
43 Записывает в bIsBase значение InEntryItem == InBaseItem
44 Вызывает SMultiColumnTableRow<FMassDebuggerArchetypeDataPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView.ToSharedRef())
```

<a id="sym-1056643"></a>

## SMassArchetypeTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 48 · function

```
TSharedRef<SWidget> SMassArchetypeTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 48–140

```
50 Объявляет — TSharedPtr<SHorizontalBox> Contents = SNew(SHorizontalBox);
52 Если (ColumnName == UE::Mass::Debugger::UI::Private::ColumnName_ArcheType)
54   Операция — Contents->AddSlot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) .IndentAmount(32) .BaseIndentLevel(0) ]
65   Объявляет — FLinearColor Color = FLinearColor::White;
66   Если (DebuggerModel->SelectedArchetypes.Num())
68     Если (Item->bIsSelected)
70       Объявляет — const FLinearColor Foreground = FStyleColors::Foreground.GetSpecifiedColor();
71       Записывает в Color значение FMath::Lerp(Foreground, FLinearColor::Green, 0.75f)
73     Иначе
75       Объявляет — const float DistanceToSelected = DebuggerModel->MinDistanceToSelectedArchetypes(Item);
76       Записывает в Color значение UE::Mass::Debugger::UI::Private::GetArchetypeDistanceColor(DistanceToSelected)
77       Если (Item->ArchetypeStats.EntitiesCount == 0)
79         Обновляет Color.A операцией *= с 0.5f
83   Иначе
85     Записывает в Color значение FLinearColor::White
86     Если (Item->ArchetypeStats.EntitiesCount == 0)
88       Обновляет Color.A операцией *= с 0.5f
91   Операция — Contents->AddSlot() [ SNew(STextBlock) .Text(Item->Label) .ToolTipText(Item->LabelTooltip) .ColorAndOpacity(Color) ]
99   Если (bIsBase)
101     Операция — Contents->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(6,0)) .AutoWidth() [ SNew(SBorder) .BorderImage(FMassDebuggerStyle::GetBrush("MassDebug.Label.Background")) .Padding(FMargin(4, 1)) [ SNew(STextBlock) .TextStyle(FMassDebuggerStyle::Get(), TEXT("MassDebug.Label.Text")) .Text(LOCTEXT("ArchetypeDiffBase", "BASE")) .ToolTipText(LOCTEXT("ArchetypeDiffBaseTootip", "Base archetype used for diffing.")) ] ]
118 Иначе
118   Если (ColumnName == UE::Mass::Debugger::UI::Private::ColumnName_Hash)
120     Операция — Contents->AddSlot() .Padding(5, 0) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Mono", 9)) .Text(Item->HashLabel) ]
128   Иначе
128     Если (ColumnName == UE::Mass::Debugger::UI::Private::ColumnName_Entities)
130       Операция — Contents->AddSlot() .Padding(5, 0) [ SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%d"), Item->ArchetypeStats.EntitiesCount))) .Justification(ETextJustify::Right) ]
139 Возвращает Contents.ToSharedRef()
```

<a id="sym-1056644"></a>

## SMassArchetypesView::Construct

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 150 · function

```
void SMassArchetypesView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 150–234

```
152 Вызывает Initialize(InDebuggerModel)
154 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(.4f) .MinSize(350.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(ArchetypesTreeView, STreeView<TSharedPtr<FMassDebuggerArchetypeData>>) .TreeItemsSource(&TreeViewSource) .HeaderRow(SNew(SHeaderRow) +SHeaderRow::Column(UE::Mass::Debugger::UI::Private::ColumnName_ArcheType) .DefaultLabel(LOCTEXT("ArchetypeColumnHeader", "Archetype")) .FillWidth(0.70f) +SHeaderRow::Column(UE::Mass::Debugger::UI::Private::ColumnName_Hash) .DefaultLabel(LOCTEXT("HashColumnHeader", "Hash")) .FillSized(100) +SHeaderRow::Column(UE::Mass::Debugger::UI::Private::ColumnName_Entities) .DefaultLabel(LOCTEXT("EntitiesColumnHeader", "Entities")) .FillSized(60) ) .OnGenerateRow_Lambda([this](TSharedPtr<FMassDebuggerArchetypeData> Item, const TSharedPtr<STableViewBase>& OwnerTable) { return SNew(SMassArchetypeTableRow, OwnerTable, Item, DiffBase, DebuggerModel); }) .OnGetChildren_Lambda([](TSharedPtr<FMassDebuggerArchetypeData> InItem, TArray<TSharedPtr<FMassDebuggerArchetypeData>>& OutChildren) { if (InItem->Children.Num()) { OutChildren.Append(InItem->Children); } }) .OnSelectionChanged(this, &SMassArchetypesView::HandleSelectionChanged) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(STextBlock) .Text_Lambda([this]() { int32 ActiveCount = 0; int32 TotalCount = 0; for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : DebuggerModel->CachedArchetypeRepresentatives) { TotalCount++; if (ArchetypeData->ArchetypeStats.EntitiesCount > 0) { ActiveCount++; } for (const TSharedPtr<FMassDebuggerArchetypeData>& ChildArchetypeData : ArchetypeData->Children) { TotalCount++; if (ChildArchetypeData->ArchetypeStats.EntitiesCount > 0) { ActiveCount++; } } } return FText::Format(LOCTEXT("ArchetypeInfoFormat", "{0} archetypes, {1} active, {2} selected"), TotalCount, ActiveCount, DebuggerModel->SelectedArchetypes.Num()); }) ] ] + SSplitter::Slot() .Value(.6f) [ SAssignNew(SelectedArchetypesView, SScrollBox) ] ]
233 Вызывает RebuildSelectedView()
```

<a id="sym-1056645"></a>

## SMassArchetypesView::Construct::__anon7e8b0cd50102

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 180 · function

```
SMassArchetypesView::Construct::__anon7e8b0cd50102(TSharedPtr<FMassDebuggerArchetypeData> Item, const TSharedPtr<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает SNew(SMassArchetypeTableRow, OwnerTable, Item, DiffBase, DebuggerModel)
```

<a id="sym-1056646"></a>

## SMassArchetypesView::Construct::__anon7e8b0cd50202

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 184 · function

```
SMassArchetypesView::Construct::__anon7e8b0cd50202(TSharedPtr<FMassDebuggerArchetypeData> InItem, TArray<TSharedPtr<FMassDebuggerArchetypeData>>& OutChildren)
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — []
185 Если (InItem->Children.Num())
187   Вызывает OutChildren.Append(InItem->Children)
```

<a id="sym-1056647"></a>

## SMassArchetypesView::Construct::__anon7e8b0cd50302

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 199 · function

```
SMassArchetypesView::Construct::__anon7e8b0cd50302()
```

Лямбда AST · строки 199–222

```
198 Захват лямбды — [this]
200 Объявляет — int32 ActiveCount = 0;
201 Объявляет — int32 TotalCount = 0;
202 Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : DebuggerModel->CachedArchetypeRepresentatives)
204   Операция — TotalCount++
205   Если (ArchetypeData->ArchetypeStats.EntitiesCount > 0)
207     Операция — ActiveCount++
210   Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ChildArchetypeData : ArchetypeData->Children)
212     Операция — TotalCount++
213     Если (ChildArchetypeData->ArchetypeStats.EntitiesCount > 0)
215       Операция — ActiveCount++
220 Возвращает FText::Format(LOCTEXT("ArchetypeInfoFormat", "{0} archetypes, {1} active, {2} selected"), TotalCount, ActiveCount, DebuggerModel->SelectedArchetypes.Num())
```

<a id="sym-1056648"></a>

## SMassArchetypesView::RebuildSelectedView

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 236 · function

```
void SMassArchetypesView::RebuildSelectedView()
```

AST · строки 236–314

```
238 Вызывает SelectedArchetypesView->ClearChildren()
240 Если (DebuggerModel->SelectedArchetypes.Num() > 1)
243   Объявляет — int32 EntitiesCount = 0;
244   Объявляет — int32 ChunksCount = 0;
245   Объявляет — SIZE_T AllocatedSize = 0;
246   Объявляет — SIZE_T WastedEntityMemory = 0;
248   Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : DebuggerModel->SelectedArchetypes)
250     Обновляет EntitiesCount операцией += с ArchetypeData->ArchetypeStats.EntitiesCount
251     Обновляет ChunksCount операцией += с ArchetypeData->ArchetypeStats.ChunksCount
252     Обновляет AllocatedSize операцией += с ArchetypeData->ArchetypeStats.AllocatedSize
253     Обновляет WastedEntityMemory операцией += с ArchetypeData->ArchetypeStats.WastedEntityMemory
256   Объявляет — float ChunkOccupancy = 0.f;
257   Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : DebuggerModel->SelectedArchetypes)
259     Если (ArchetypeData->ArchetypeStats.ChunksCount)
261       Объявляет — const float AverageEntitiesPerChunkActual = float(ArchetypeData->ArchetypeStats.EntitiesCount) / ArchetypeData->ArchetypeStats.ChunksCount;
262       Объявляет — const float Occupancy = AverageEntitiesPerChunkActual / ArchetypeData->ArchetypeStats.EntitiesCountPerChunk;
265       Обновляет ChunkOccupancy операцией += с Occupancy * ArchetypeData->ArchetypeStats.EntitiesCount / EntitiesCount
269   Объявляет — const FText TotalDescription = FText::Format(LOCTEXT("ArchetypesSelectionTotalsContent", "EntitiesCount: {0}\
				\nAllocated memory: {1}\
				\nWasted memory: {2} ({3}%)\
				\nTotal chunks: {4}\
				\nChunk occupancy: {5}") , FText::AsNumber(EntitiesCount), FText::AsMemory(AllocatedSize) , FText::AsMemory(WastedEntityMemory), FText::AsNumber(float(WastedEntityMemory) * 100.f / AllocatedSize) , FText::AsNumber(ChunksCount), FText::AsNumber(ChunkOccupancy));
278   Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
280   Операция — Box->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(SRichTextBlock) .Text(LOCTEXT("ArchetypesSelectionTotals", "Total")) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "LargeText") ]
290   Операция — Box->AddSlot() .AutoHeight() .Padding(0, 4) [ SNew(STextBlock) .Text(TotalDescription) ]
298   Операция — SelectedArchetypesView->AddSlot() .Padding(4) [ Box ]
305 Объявляет — const EMassBitSetDiffPrune Prune = DebuggerModel->SelectedArchetypes.Num() > 1 ? EMassBitSetDiffPrune::Same : EMassBitSetDiffPrune::None;
307 Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : DebuggerModel->SelectedArchetypes)
309   Операция — SelectedArchetypesView->AddSlot() [ SNew(SMassArchetype, ArchetypeData, DiffBase, Prune, DebuggerModel.ToSharedRef()) ]
```

<a id="sym-1056649"></a>

## SMassArchetypesView::HandleSelectionChanged

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 316 · function

```
void SMassArchetypesView::HandleSelectionChanged(TSharedPtr<FMassDebuggerArchetypeData> InNode,ESelectInfo::Type InSelectInfo)
```

AST · строки 316–326

```
318 Если (!DebuggerModel || InSelectInfo == ESelectInfo::Direct)
320   Завершает вызов без значения
323 Объявляет — TArray<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes;
324 Вызывает ArchetypesTreeView->GetSelectedItems(SelectedArchetypes)
325 Вызывает DebuggerModel->SelectArchetypes(SelectedArchetypes, InSelectInfo)
```

<a id="sym-1056650"></a>

## SMassArchetypesView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 328 · function

```
void SMassArchetypesView::OnRefresh()
```

AST · строки 328–344

```
330 Вызывает TreeViewSource.Reset()
332 Если (DebuggerModel)
334   Записывает в TreeViewSource значение DebuggerModel->CachedArchetypeRepresentatives
336   Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : TreeViewSource)
338     Вызывает ArchetypesTreeView->SetItemExpansion(ArchetypeData, true)
342 Вызывает ArchetypesTreeView->RequestListRefresh()
343 Вызывает RebuildSelectedView()
```

<a id="sym-1056651"></a>

## SMassArchetypesView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 346 · function

```
void SMassArchetypesView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

AST · строки 346–352

```
348 Если (DebuggerModel)
350   Вызывает OnArchetypesSelected(DebuggerModel->SelectedArchetypes, ESelectInfo::Direct)
```

<a id="sym-1056652"></a>

## SMassArchetypesView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.cpp, строка 354 · function

```
void SMassArchetypesView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

AST · строки 354–383

```
356 Если (SelectInfo == ESelectInfo::Direct)
358   Вызывает ArchetypesTreeView->ClearSelection()
359   Если (SelectedArchetypes.Num())
361     Перебор — for (const TSharedPtr<FMassDebuggerArchetypeData>& ArchetypeData : SelectedArchetypes)
363       Вызывает ArchetypesTreeView->SetItemSelection(ArchetypeData, true)
367     Вызывает ArchetypesTreeView->RequestScrollIntoView(SelectedArchetypes[0])
371 Записывает в DiffBase значение nullptr
372 Если (SelectedArchetypes.Num() == 1)
374   Записывает в DiffBase значение SelectedArchetypes[0]->Parent.Pin()
376 Иначе
376   Если (SelectedArchetypes.Num() > 1)
378     Записывает в DiffBase значение SelectedArchetypes[0]
381 Вызывает ArchetypesTreeView->RebuildList()
382 Вызывает RebuildSelectedView()
```

<a id="sym-1056653"></a>

## SMassArchetypesView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 18 · function

```
SMassArchetypesView::SLATE_BEGIN_ARGS(SMassArchetypesView)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1056654"></a>

## SMassArchetypesView::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 21 · prototype

```
SMassArchetypesView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056655"></a>

## SMassArchetypesView::HandleSelectionChanged

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 25 · prototype

```
void SMassArchetypesView::HandleSelectionChanged(TSharedPtr<FMassDebuggerArchetypeData> InNode,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056649)

<a id="sym-1056656"></a>

## SMassArchetypesView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 28 · prototype

```
void SMassArchetypesView::OnRefresh()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056650)

<a id="sym-1056657"></a>

## SMassArchetypesView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 29 · prototype

```
void SMassArchetypesView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056651)

<a id="sym-1056658"></a>

## SMassArchetypesView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 30 · prototype

```
void SMassArchetypesView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056652)

<a id="sym-1056659"></a>

## SMassArchetypesView::RebuildSelectedView

Source/Editor/MassEntityDebugger/Private/SMassArchetypesView.h, строка 32 · prototype

```
void SMassArchetypesView::RebuildSelectedView()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056648)

<a id="sym-1056660"></a>

## SMassBitSet::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 32 · function

```
SMassBitSet::SLATE_BEGIN_ARGS(SMassBitSet)
```

AST · строки 32–36

```
33 Инициализирует — : _SlotPadding(5.f) , _TextColor(FLinearColor(1.f, 1.f, 1.f)) , _BackgroundBrush(FMassDebuggerStyle::GetBrush("MassDebug.Fragment"))
36 Пустое тело функции.
```

<a id="sym-1056661"></a>

## SMassBitSet::SLATE_ATTRIBUTE

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 37 · function

```
SMassBitSet::SLATE_ATTRIBUTE(FMargin,SlotPadding)
```

Границы Ctags · строки 37–45

```
44 Вызывает Construct(InArgs, DebuggerModel, Label, MakeArrayView(&BitSet, 1))
```

<a id="sym-1056662"></a>

## SMassBitSet::Construct

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 47 · function

```
void SMassBitSet::Construct(const SMassBitSet::FArguments & InArgs,TSharedRef<FMassDebuggerModel> DebuggerModel,const FString & Label,TConstArrayView<TBitSet> BitSets,TConstArrayView<const FSlateBrush * > InBrushes=TConstArrayView<const FSlateBrush * > ())
```

AST · строки 47–78

```
51 Объявляет — TSharedRef<SWrapBox> ButtonBox = SNew(SWrapBox).UseAllottedSize(true);
53 Цикл — for (int i = 0; i < BitSets.Num(); ++i)
55   Объявляет — const FSlateBrush* Brush = InBrushes.IsValidIndex(i) ? InBrushes[i] : InArgs._BackgroundBrush.Get();
56   Вызывает AddBitSet(InArgs, ButtonBox, BitSets[i], Brush, DebuggerModel)
59 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(150.0f) .Padding(FMargin(0.0f, InArgs._SlotPadding.Get().Top, 0.0f, InArgs._SlotPadding.Get().Bottom)) [ SNew(STextBlock) .Text(FText::FromString(Label)) ] ] + SHorizontalBox::Slot() [ ButtonBox ] ]
```

<a id="sym-1056663"></a>

## SMassBitSet::AddBitSet

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 81 · function

```
void SMassBitSet::AddBitSet(const SMassBitSet::FArguments & InArgs,TSharedRef<SWrapBox> & ButtonBox,const TBitSet & BitSet,const FSlateBrush * Brush,TSharedRef<FMassDebuggerModel> DebuggerModel)
```

AST · строки 81–111

```
84 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
85   Объявляет — TArray<FName> TypeNames;
86   Вызывает BitSet.DebugGetIndividualNames(TypeNames)
88   Перебор — for (const FName& Name : TypeNames)
90     Операция — ButtonBox->AddSlot() .Padding(InArgs._SlotPadding) [ SNew(SBorder) .ColorAndOpacity(InArgs._TextColor) .BorderImage(Brush) [ SNew(SButton) .OnClicked_Lambda([Name, DebuggerModel]() { DebuggerModel->SelectFragment(Name); return FReply::Handled(); }) [ SNew(STextBlock) .Text(FText::FromName(Name)) ] ] ]
```

<a id="sym-1056664"></a>

## SMassBitSet::AddBitSet::__anon278b16f20102

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 99 · function

```
SMassBitSet::AddBitSet::__anon278b16f20102()
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [Name, DebuggerModel]
100 Вызывает DebuggerModel->SelectFragment(Name)
101 Возвращает FReply::Handled()
```

<a id="sym-1056665"></a>

## SMassBitSetDiff::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 125 · function

```
SMassBitSetDiff::SLATE_BEGIN_ARGS(SMassBitSetDiff)
```

AST · строки 125–129

```
126 Инициализирует — : _SlotPadding(5.f) , _TextColor(FLinearColor(1.f, 1.f, 1.f)) , _BackgroundBrush(FMassDebuggerStyle::GetBrush("MassDebug.Fragment"))
129 Пустое тело функции.
```

<a id="sym-1056666"></a>

## SMassBitSetDiff::SLATE_ATTRIBUTE

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 130 · function

```
SMassBitSetDiff::SLATE_ATTRIBUTE(FMargin,SlotPadding)
```

Границы Ctags · строки 130–170

```
138 Объявляет — TSharedRef<SWrapBox> ButtonBox = SNew(SWrapBox).UseAllottedSize(true);
140 Объявляет — const FSlateBrush* Brush = InArgs._BackgroundBrush.Get();
141 Вызывает AddBitSet(InArgs, ButtonBox, BaseBitSet, BitSet, Brush, Prune, DebuggerModel)
143 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .MinDesiredWidth(150.0f) .Padding(FMargin(0.0f, InArgs._SlotPadding.Get().Top, 0.0f, InArgs._SlotPadding.Get().Bottom)) [ SNew(SButton) .OnClicked_Lambda([DebuggerModel, Label]() { DebuggerModel->SelectFragment(FName(*Label)); return FReply::Handled(); }) [ SNew(STextBlock) .Text(FText::FromString(Label)) ] ] ] + SHorizontalBox::Slot() [ ButtonBox ] ]
```

<a id="sym-1056667"></a>

## SMassBitSetDiff::SLATE_ATTRIBUTE::__anon278b16f20202

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 155 · function

```
SMassBitSetDiff::SLATE_ATTRIBUTE::__anon278b16f20202()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [DebuggerModel, Label]
156 Вызывает DebuggerModel->SelectFragment(FName(*Label))
157 Возвращает FReply::Handled()
```

<a id="sym-1056668"></a>

## SMassBitSetDiff::AddBitSet

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 173 · function

```
void SMassBitSetDiff::AddBitSet(const SMassBitSetDiff::FArguments & InArgs,TSharedRef<SWrapBox> & ButtonBox,const TBitSet & BaseBitSet,const TBitSet & BitSet,const FSlateBrush * Brush,const EMassBitSetDiffPrune Prune,TSharedRef<FMassDebuggerModel> DebuggerModel)
```

AST · строки 173–278

```
176 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
177   Объявляет — TBitSet CombinedBitSet = BaseBitSet + BitSet;
178   Объявляет — int32 SameCount = 0;
180   Цикл — for (auto It = CombinedBitSet.GetIndexIterator(); It; ++It)
182     Объявляет — const bool bInBase = BaseBitSet.IsBitSet(*It);
183     Объявляет — const bool bInCurr = BitSet.IsBitSet(*It);
185     Если (Prune == EMassBitSetDiffPrune::Same && bInBase && bInCurr)
187       Операция — SameCount++
188       Переходит к следующей итерации — continue;
191     Объявляет — FString Name = CombinedBitSet.DebugGetStructTypeName(*It).ToString();
192     Объявляет — FLinearColor BorderColor = FLinearColor::White;
193     Объявляет — FLinearColor TextColor = InArgs._TextColor.Get();
195     Объявляет — FText Tooltip;
197     Объявляет — const FSlateBrush* Icon = nullptr;
199     Если (bInBase && bInCurr)
202       Обновляет BorderColor.A операцией *= с 0.6f
203       Обновляет TextColor.A операцией *= с 0.75f
204       Записывает в Tooltip значение LOCTEXT("DiffExistsInBase", "Exists in base.")
206     Иначе
206       Если (!bInBase && bInCurr)
209         Записывает в TextColor значение FMath::Lerp(TextColor, FLinearColor::White, 0.9f)
210         Записывает в Icon значение FAppStyle::Get().GetBrush("Icons.Plus")
211         Записывает в Tooltip значение LOCTEXT("DiffAddedToBase", "Added to base.")
213       Иначе
216         Обновляет BorderColor.A операцией *= с 0.25f
217         Обновляет TextColor.A операцией *= с 0.5f
218         Записывает в Icon значение FAppStyle::Get().GetBrush("Icons.Minus")
219         Записывает в Tooltip значение LOCTEXT("DiffRemovedFromBase", "Removed from base.")
222     Операция — ButtonBox->AddSlot() .Padding(InArgs._SlotPadding) [ SNew(SBorder) .BorderImage(Brush) .BorderBackgroundColor(BorderColor) .ColorAndOpacity(TextColor) .ToolTipText(Tooltip) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(3,0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Icon) .Visibility_Lambda([Icon] { return Icon != nullptr ? EVisibility::Visible : EVisibility::Collapsed; }) .DesiredSizeOverride(FVector2D(10.0f, 10.0f)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked_Lambda([Name, DebuggerModel]() { DebuggerModel->SelectFragment(FName(*Name)); return FReply::Handled(); }) [ SNew(STextBlock) .Text(FText::FromString(Name)) ] ] ] ]
261   Если (SameCount > 0)
263     Операция — ButtonBox->AddSlot() .Padding(InArgs._SlotPadding) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("SameFragmentsFormat", "{0} same fragments"), FText::AsNumber(SameCount))) ] ]
```

<a id="sym-1056669"></a>

## SMassBitSetDiff::AddBitSet::__anon278b16f20302

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 239 · function

```
SMassBitSetDiff::AddBitSet::__anon278b16f20302
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [Icon]
239 Возвращает Icon != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1056670"></a>

## SMassBitSetDiff::AddBitSet::__anon278b16f20402

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 248 · function

```
SMassBitSetDiff::AddBitSet::__anon278b16f20402()
```

Лямбда AST · строки 248–251

```
247 Захват лямбды — [Name, DebuggerModel]
249 Вызывает DebuggerModel->SelectFragment(FName(*Name))
250 Возвращает FReply::Handled()
```

<a id="sym-1056671"></a>

## UE::Mass::Debugger::UI::AddBitSet

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 284 · function

```
void UE::Mass::Debugger::UI::AddBitSet(TSharedRef<SVerticalBox> & Box,const TBitSet & BitSetAccess,const FString & Label,const FSlateBrush * Brush,TSharedRef<FMassDebuggerModel> DebuggerModel)
```

AST · строки 284–297

```
286 Если (BitSetAccess.IsEmpty() == false)
288   Операция — Box->AddSlot() .AutoHeight() .Padding(0, 8) [ SNew(SMassBitSet<TBitSet>, DebuggerModel, Label, BitSetAccess) .BackgroundBrush(Brush) .SlotPadding(5.0f) ]
```

<a id="sym-1056672"></a>

## UE::Mass::Debugger::UI::AddBitSetDiff

Source/Editor/MassEntityDebugger/Private/SMassBitSet.h, строка 300 · function

```
void UE::Mass::Debugger::UI::AddBitSetDiff(TSharedRef<SVerticalBox> & Box,const TBitSet & BaseBitSet,const TBitSet & BitSet,const FString & Label,const FSlateBrush * Brush,const EMassBitSetDiffPrune Prune,TSharedRef<FMassDebuggerModel> DebuggerModel)
```

AST · строки 300–314

```
303 Если (BaseBitSet.IsEmpty() == false || BitSet.IsEmpty() == false)
305   Операция — Box->AddSlot() .AutoHeight() .Padding(0, 8) [ SNew(SMassBitSetDiff<TBitSet>, Label, BaseBitSet, BitSet, Prune, DebuggerModel) .BackgroundBrush(Brush) .SlotPadding(5.0f) ]
```

<a id="sym-1056673"></a>

## SMassBreakpointsView::Construct

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 19 · function

```
void SMassBreakpointsView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InModel)
```

AST · строки 19–159

```
21 Вызывает Initialize(InModel)
23 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
24   Вызывает InModel->OnEditorBreakpointsChangedDelegate.AddSP(this, &SMassBreakpointsView::RefreshBreakpoints)
25   Вызывает InModel->OnQueriesChangedDelegate.AddSP(this, &SMassBreakpointsView::RefreshBreakpoints)
27   Записывает в TriggerTypeOptions значение { MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::None)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::EntityCreate)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::EntityDestroy)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentAdd)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentRemove)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::TagAdd)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::TriggerTypeToString( UE::Mass::Debug::FBreakpoint::ETriggerType::TagRemove)) }
48   Вызывает check(TriggerTypeOptions.Num() == static_cast<int32>(UE::Mass::Debug::FBreakpoint::ETriggerType::MAX))
50   Перебор — for (TSharedPtr<FString>& TypeStringPtr : TriggerTypeOptions)
52     Объявляет — UE::Mass::Debug::FBreakpoint::ETriggerType Trigger;
53     Если (TypeStringPtr && UE::Mass::Debug::FBreakpoint::StringToTriggerType(*TypeStringPtr, Trigger))
55       Вызывает TriggerMap.Add(Trigger, TypeStringPtr)
59   Записывает в FilterTypeOptions значение { MakeShared<FString>(UE::Mass::Debug::FBreakpoint::FilterTypeToString( UE::Mass::Debug::FBreakpoint::EFilterType::None)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::FilterTypeToString( UE::Mass::Debug::FBreakpoint::EFilterType::SpecificEntity)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::FilterTypeToString( UE::Mass::Debug::FBreakpoint::EFilterType::SelectedEntity)), MakeShared<FString>(UE::Mass::Debug::FBreakpoint::FilterTypeToString( UE::Mass::Debug::FBreakpoint::EFilterType::Query)) }
70   Перебор — for (TSharedPtr<FString>& TypeStringPtr : FilterTypeOptions)
72     Объявляет — UE::Mass::Debug::FBreakpoint::EFilterType Filter;
73     Если (TypeStringPtr && UE::Mass::Debug::FBreakpoint::StringToFilterType(*TypeStringPtr, Filter))
75       Вызывает FilterMap.Add(Filter, TypeStringPtr)
79   Записывает в BreakpointsListView значение SNew(SListView<TSharedPtr<FMassDebuggerBreakpointData>>) .ListItemsSource(&InModel->CachedBreakpoints) .OnGenerateRow(this, &SMassBreakpointsView::OnGenerateBreakpointRow) .HeaderRow( SNew(SHeaderRow) + SHeaderRow::Column("Enabled") .DefaultLabel(FText::GetEmpty()) .FixedWidth(128) + SHeaderRow::Column("TriggerType") .DefaultLabel(LOCTEXT("TriggerTypeColumn", "Trigger Type")) .FillWidth(0.2f) + SHeaderRow::Column("Trigger") .DefaultLabel(LOCTEXT("TriggerColumn", "Trigger")) .FillWidth(0.2f) + SHeaderRow::Column("FilterType") .DefaultLabel(LOCTEXT("FilterTypeColumn", "Filter Type")) .FillWidth(0.2f) + SHeaderRow::Column("Filter") .DefaultLabel(LOCTEXT("FilterColumn", "Filter")) .FillWidth(0.2f) + SHeaderRow::Column(TEXT("HitCount")) .DefaultLabel(LOCTEXT("HitCount", "Hit Count")) .FillWidth(0.2f) )
104   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(4) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("NewBreakpointTooltip", "New Breakpoint")) .OnClicked(this, &SMassBreakpointsView::NewBreakpointClicked) [ SNew(SImage).Image(FAppStyle::GetBrush("Icons.PlusCircle")) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("PasteBreakpointTooltip", "Paste Breakpoint")) .OnClicked(this, &SMassBreakpointsView::PasteBreakpointClicked) [ SNew(SImage).Image(FAppStyle::GetBrush("GenericCommands.Paste")) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(0,0,4,0) [ SNew(SButton) .ToolTipText(LOCTEXT("SaveBreakpointsTooltip", "Save Breakpoints")) .OnClicked(this, &SMassBreakpointsView::SaveBreakpointsClicked) [ SNew(SImage).Image(FAppStyle::GetBrush("Icons.SaveModified")) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(0,0,4,0) [ SNew(SButton) .ToolTipText(LOCTEXT("ClearAllBreakpoints", "Clear All Breakpoints")) .OnClicked(this, &SMassBreakpointsView::ClearBreakpointsClicked) [ SNew(SImage).Image(FAppStyle::GetBrush("Icons.Delete")) ] ] ] + SVerticalBox::Slot().FillHeight(1.f).Padding(4) [ BreakpointsListView.ToSharedRef() ] ]
153   Ветка препроцессора — #else
154     Операция — ChildSlot [ SNew(STextBlock).Text(LOCTEXT("DebugNotEnabled", "Mass Entity Debugging Not Enabled")) ]
```

<a id="sym-1056674"></a>

## SMassBreakpointsView::RefreshBreakpoints

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 161 · function

```
void SMassBreakpointsView::RefreshBreakpoints()
```

AST · строки 161–169

```
163 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
164   Если (BreakpointsListView.IsValid())
166     Вызывает BreakpointsListView->RebuildList()
```

<a id="sym-1056675"></a>

## SMassBreakpointsView::ClearBreakpointsClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 171 · function

```
FReply SMassBreakpointsView::ClearBreakpointsClicked()
```

AST · строки 171–180

```
173 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
174   Если (DebuggerModel)
176     Вызывает DebuggerModel->RemoveAllBreakpoints()
179 Возвращает FReply::Handled()
```

<a id="sym-1056676"></a>

## SMassBreakpointsView::SaveBreakpointsClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 182 · function

```
FReply SMassBreakpointsView::SaveBreakpointsClicked()
```

AST · строки 182–191

```
184 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
185   Если (DebuggerModel)
187     Вызывает DebuggerModel->SaveBreakpointsToDisk()
190 Возвращает FReply::Handled()
```

<a id="sym-1056677"></a>

## SMassBreakpointsView::PasteBreakpointClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 193 · function

```
FReply SMassBreakpointsView::PasteBreakpointClicked()
```

AST · строки 193–205

```
195 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
196   Если (DebuggerModel)
198     Объявляет — FString ClipboardText;
199     Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
201     Вызывает DebuggerModel->CreateBreakpointFromString(ClipboardText)
204 Возвращает FReply::Handled()
```

<a id="sym-1056678"></a>

## SMassBreakpointsView::NewBreakpointClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 207 · function

```
FReply SMassBreakpointsView::NewBreakpointClicked()
```

AST · строки 207–216

```
209 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
210   Если (DebuggerModel)
212     Вызывает DebuggerModel->CreateBreakpoint()
215 Возвращает FReply::Handled()
```

<a id="sym-1056679"></a>

## SMassBreakpointsView::OnGenerateBreakpointRow

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 218 · function

```
TSharedRef<ITableRow> SMassBreakpointsView::OnGenerateBreakpointRow(TSharedPtr<FMassDebuggerBreakpointData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 218–223

```
222 Возвращает SNew(SMassBreakpointsView::SBreakpointTableRow, OwnerTable, SharedThis(this), InItem.ToSharedRef(), DebuggerModel.ToSharedRef())
```

<a id="sym-1056680"></a>

## SMassBreakpointsView::SBreakpointTableRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 225 · function

```
void SMassBreakpointsView::SBreakpointTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<SMassBreakpointsView> InParentView,TSharedRef<FMassDebuggerBreakpointData> InBreakpointData,TSharedRef<FMassDebuggerModel> InModel)
```

Границы Ctags · строки 225–231

```
227 Записывает в BreakpointData значение InBreakpointData
228 Записывает в DebuggerModel значение InModel
229 Записывает в ParentView значение InParentView
230 Вызывает SMultiColumnTableRow<TSharedPtr<FMassDebuggerBreakpointData>>::Construct(SMultiColumnTableRow<TSharedPtr<FMassDebuggerBreakpointData>>::FArguments(), InOwnerTableView)
```

<a id="sym-1056681"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 233 · function

```
TSharedRef<SWidget> SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

Границы Ctags · строки 233–603

```
235 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
236   Объявляет — TSharedPtr<FMassDebuggerBreakpointData> Data = BreakpointData.Pin();
237   Объявляет — TSharedPtr<SMassBreakpointsView> View = ParentView.Pin();
239   Если (!Data || !View)
241     Возвращает SNullWidget::NullWidget
244   Если (ColumnId == "Enabled")
246     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SCheckBox) .IsChecked_Lambda([WeakItem = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin()) { return Item->BreakpointInstance.bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([WeakItem = BreakpointData, WeakModel = DebuggerModel](ECheckBoxState NewState) { if (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin()) { Item->BreakpointInstance.bEnabled = (NewState == ECheckBoxState::Checked); if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { Model->ApplyBreakpointsToCurrentEnvironment(); } } }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .ToolTipText(LOCTEXT("DeleteBreakpointTooltip", "Delete Breakpoint")) .OnClicked_Lambda([WeakItem = BreakpointData, WeakModel = DebuggerModel]() { if (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin()) { if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { Model->RemoveBreakpoint(Item->BreakpointInstance.Handle); } } return FReply::Handled(); }) [ SNew(SImage).Image(FAppStyle::GetBrush("Icons.Delete")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .ToolTipText(LOCTEXT("CopyBreakpointTooltip", "Copy Breakpoint")) .OnClicked_Lambda([WeakItem = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin()) { FString JsonString; const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString); FJsonSerializer::Serialize(Item->SerializeToJson().ToSharedRef(), Writer); FPlatformApplicationMisc::ClipboardCopy(*JsonString); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericCommands.Copy")) ] ]
317   Иначе
317     Если (ColumnId == "TriggerType")
319       Возвращает SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&View->TriggerTypeOptions) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Str) { return SNew(STextBlock).Text(FText::FromString(*Str)); }) .OnSelectionChanged_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel](TSharedPtr<FString> Str, ESelectInfo::Type) { UE::Mass::Debug::FBreakpoint::ETriggerType NewType; TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin(); if (Data && Str && UE::Mass::Debug::FBreakpoint::StringToTriggerType(*Str, NewType)) { Data->BreakpointInstance.TriggerType = NewType; if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { Model->ApplyBreakpointsToCurrentEnvironment(); } } }) .InitiallySelectedItem(View->TriggerMap[Data->BreakpointInstance.TriggerType]) [ SNew(STextBlock) .Text_Lambda([WeakData = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { return FText::FromString(UE::Mass::Debug::FBreakpoint::TriggerTypeToString(Data->BreakpointInstance.TriggerType)); } return LOCTEXT("BreakpointInvalid", "Invalid Breakpoint"); }) ]
351     Иначе
351       Если (ColumnId == "Trigger")
353         Если (Data->BreakpointInstance.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::ProcessorExecute)
355           Возвращает SNew(SSearchableComboBox) .OptionsSource(&DebuggerModel.Pin()->ProcessorNames) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Str) { if (Str) { return SNew(STextBlock) .Text(FText::FromString(*Str)); } return SNew(STextBlock) .Text(LOCTEXT("ProcessorNone", "None")); }) .OnSelectionChanged_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel](TSharedPtr<FString> Str, ESelectInfo::Type) { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { if (Str) { Data->TriggerName = *Str; } else { Data->TriggerName.Empty(); } if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { Data->ReconcileDataFromNames(*Model); Model->ApplyBreakpointsToCurrentEnvironment(); } } }) [ SNew(STextBlock).Text_Lambda([WeakData = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { return FText::FromString(Data->TriggerName); } return LOCTEXT("SelectProcessor","Select Processor"); }) ]
398         Иначе
398           Если (Data->BreakpointInstance.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentWrite || Data->BreakpointInstance.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentAdd || Data->BreakpointInstance.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::FragmentRemove)
402             Возвращает SNew(SSearchableComboBox) .OptionsSource(&DebuggerModel.Pin()->FragmentNames) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Str) { if (Str) { return SNew(STextBlock) .Text(FText::FromString(*Str)); } return SNew(STextBlock) .Text(LOCTEXT("FragmentNone", "None")); }) .OnSelectionChanged_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel](TSharedPtr<FString> Str, ESelectInfo::Type) { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { if (Str) { Data->TriggerName = *Str; } else { Data->TriggerName.Empty(); } if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); !Model->IsStale()) { Data->ReconcileDataFromNames(*Model); Data->ApplyToEngine(*Model); } } }) [ SNew(STextBlock).Text_Lambda([WeakData = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { return FText::FromString(Data->TriggerName); } return LOCTEXT("SelectFragment", "Select Fragment"); }) ]
445           Иначе
445             Если (Data->BreakpointInstance.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::TagAdd || Data->BreakpointInstance.TriggerType == UE::Mass::Debug::FBreakpoint::ETriggerType::TagRemove)
448               Возвращает SNew(SSearchableComboBox) .OptionsSource(&DebuggerModel.Pin()->TagNames) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Str) { if (Str) { return SNew(STextBlock) .Text(FText::FromString(*Str)); } return SNew(STextBlock) .Text(LOCTEXT("TagNone", "None")); }) .OnSelectionChanged_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel](TSharedPtr<FString> Str, ESelectInfo::Type) { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { if (Str) { Data->TriggerName = *Str; } else { Data->TriggerName.Empty(); } if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); !Model->IsStale()) { Data->ReconcileDataFromNames(*Model); Data->ApplyToEngine(*Model); } } }) [ SNew(STextBlock).Text_Lambda([WeakData = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { return FText::FromString(Data->TriggerName); } return LOCTEXT("SelectTag", "Select Tag"); }) ]
491         Возвращает SNullWidget::NullWidget
493       Иначе
493         Если (ColumnId == "FilterType")
495           Возвращает SNew(SComboBox<TSharedPtr<FString>>) .OptionsSource(&View->FilterTypeOptions) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Str) { return SNew(STextBlock).Text(FText::FromString(*Str)); }) .OnSelectionChanged_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel](TSharedPtr<FString> Str, ESelectInfo::Type) { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { UE::Mass::Debug::FBreakpoint::EFilterType NewType; if (UE::Mass::Debug::FBreakpoint::StringToFilterType(*Str, NewType)) { Data->BreakpointInstance.FilterType = NewType; if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { Model->ApplyBreakpointsToCurrentEnvironment(); } } } }) .InitiallySelectedItem(View->FilterMap[Data->BreakpointInstance.FilterType]) [ SNew(STextBlock) .Text_Lambda([WeakData = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { return FText::FromString(UE::Mass::Debug::FBreakpoint::FilterTypeToString(Data->BreakpointInstance.FilterType)); } return LOCTEXT("BreakpointInvalid", "Invalid Breakpoint"); }) ]
530         Иначе
530           Если (ColumnId == "Filter")
532             Если (Data->BreakpointInstance.FilterType == UE::Mass::Debug::FBreakpoint::EFilterType::Query)
534               Возвращает SNew(SSearchableComboBox) .OptionsSource(&DebuggerModel.Pin()->QueryNames) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Str) { if (Str) { return SNew(STextBlock) .Text(FText::FromString(*Str)); } return SNew(STextBlock) .Text(LOCTEXT("QueryNone", "None")); }) .OnSelectionChanged_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel](TSharedPtr<FString> Str, ESelectInfo::Type) { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { if (Str) { Data->FilterName = *Str; } else { Data->FilterName.Empty(); } if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { Data->ReconcileDataFromNames(*Model); Model->ApplyBreakpointsToCurrentEnvironment(); } } }) [ SNew(STextBlock) .Text_Lambda([WeakData = BreakpointData]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { if (!Data->FilterName.IsEmpty()) { return FText::FromString(Data->FilterName); } } return LOCTEXT("SelectQuery","Select Query"); }) ]
582           Иначе
582             Если (ColumnId == "HitCount")
584               Возвращает SAssignNew(HitCount, STextBlock) .Text_Lambda([WeakData = BreakpointData, WeakModel = DebuggerModel]() { if (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin()) { if (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); !Model->IsStale()) { UE::Mass::Debug::FBreakpoint* EngineBreak = FMassDebugger::FindBreakpoint(*Model->Environment->GetEntityManager(), Data->BreakpointInstance.Handle); if (EngineBreak) { return FText::AsNumber(EngineBreak->HitCount); } } } return FText::AsNumber(0); })
602 Возвращает SNullWidget::NullWidget
```

<a id="sym-1056682"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0102

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 253 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0102()
```

Лямбда AST · строки 253–259

```
252 Захват лямбды — [WeakItem = BreakpointData]
254 Если (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin())
256   Возвращает Item->BreakpointInstance.bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
258 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1056683"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0202

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 261 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0202(ECheckBoxState NewState)
```

Лямбда AST · строки 261–270

```
260 Захват лямбды — [WeakItem = BreakpointData, WeakModel = DebuggerModel]
262 Если (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin())
264   Записывает в Item->BreakpointInstance.bEnabled значение (NewState == ECheckBoxState::Checked)
265   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
267     Вызывает Model->ApplyBreakpointsToCurrentEnvironment()
```

<a id="sym-1056684"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0302

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 279 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0302()
```

Лямбда AST · строки 279–288

```
278 Захват лямбды — [WeakItem = BreakpointData, WeakModel = DebuggerModel]
280 Если (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin())
282   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
284     Вызывает Model->RemoveBreakpoint(Item->BreakpointInstance.Handle)
287 Возвращает FReply::Handled()
```

<a id="sym-1056685"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0402

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 300 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0402()
```

Лямбда AST · строки 300–310

```
299 Захват лямбды — [WeakItem = BreakpointData]
301 Если (TSharedPtr<FMassDebuggerBreakpointData> Item = WeakItem.Pin())
303   Объявляет — FString JsonString;
304   Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString);
305   Вызывает FJsonSerializer::Serialize(Item->SerializeToJson().ToSharedRef(), Writer)
307   Вызывает FPlatformApplicationMisc::ClipboardCopy(*JsonString)
309 Возвращает FReply::Handled()
```

<a id="sym-1056686"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0502

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 322 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0502(TSharedPtr<FString> Str)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — []
323 Возвращает SNew(STextBlock).Text(FText::FromString(*Str))
```

<a id="sym-1056687"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0602

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 326 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0602(TSharedPtr<FString> Str, ESelectInfo::Type)
```

Лямбда AST · строки 326–337

```
325 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
327 Объявляет — UE::Mass::Debug::FBreakpoint::ETriggerType NewType;
328 Объявляет — TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin();
329 Если (Data && Str && UE::Mass::Debug::FBreakpoint::StringToTriggerType(*Str, NewType))
331   Записывает в Data->BreakpointInstance.TriggerType значение NewType
332   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
334     Вызывает Model->ApplyBreakpointsToCurrentEnvironment()
```

<a id="sym-1056688"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0702

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 342 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0702()
```

Лямбда AST · строки 342–348

```
341 Захват лямбды — [WeakData = BreakpointData]
343 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
345   Возвращает FText::FromString(UE::Mass::Debug::FBreakpoint::TriggerTypeToString(Data->BreakpointInstance.TriggerType))
347 Возвращает LOCTEXT("BreakpointInvalid", "Invalid Breakpoint")
```

<a id="sym-1056689"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0802

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 358 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0802(TSharedPtr<FString> Str)
```

Лямбда AST · строки 358–366

```
357 Захват лямбды — []
359 Если (Str)
361   Возвращает SNew(STextBlock) .Text(FText::FromString(*Str))
364 Возвращает SNew(STextBlock) .Text(LOCTEXT("ProcessorNone", "None"))
```

<a id="sym-1056690"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0902

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 368 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0902(TSharedPtr<FString> Str, ESelectInfo::Type)
```

Лямбда AST · строки 368–386

```
367 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
369 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
371   Если (Str)
373     Записывает в Data->TriggerName значение *Str
375   Иначе
377     Вызывает Data->TriggerName.Empty()
380   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
382     Вызывает Data->ReconcileDataFromNames(*Model)
383     Вызывает Model->ApplyBreakpointsToCurrentEnvironment()
```

<a id="sym-1056691"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0a02

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 389 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0a02()
```

Лямбда AST · строки 389–395

```
388 Захват лямбды — [WeakData = BreakpointData]
390 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
392   Возвращает FText::FromString(Data->TriggerName)
394 Возвращает LOCTEXT("SelectProcessor","Select Processor")
```

<a id="sym-1056692"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0b02

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 405 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0b02(TSharedPtr<FString> Str)
```

Лямбда AST · строки 405–413

```
404 Захват лямбды — []
406 Если (Str)
408   Возвращает SNew(STextBlock) .Text(FText::FromString(*Str))
411 Возвращает SNew(STextBlock) .Text(LOCTEXT("FragmentNone", "None"))
```

<a id="sym-1056693"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0c02

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 415 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0c02(TSharedPtr<FString> Str, ESelectInfo::Type)
```

Лямбда AST · строки 415–433

```
414 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
416 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
418   Если (Str)
420     Записывает в Data->TriggerName значение *Str
422   Иначе
424     Вызывает Data->TriggerName.Empty()
427   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); !Model->IsStale())
429     Вызывает Data->ReconcileDataFromNames(*Model)
430     Вызывает Data->ApplyToEngine(*Model)
```

<a id="sym-1056694"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0d02

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 436 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0d02()
```

Лямбда AST · строки 436–442

```
435 Захват лямбды — [WeakData = BreakpointData]
437 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
439   Возвращает FText::FromString(Data->TriggerName)
441 Возвращает LOCTEXT("SelectFragment", "Select Fragment")
```

<a id="sym-1056695"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0e02

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 451 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0e02(TSharedPtr<FString> Str)
```

Лямбда AST · строки 451–459

```
450 Захват лямбды — []
452 Если (Str)
454   Возвращает SNew(STextBlock) .Text(FText::FromString(*Str))
457 Возвращает SNew(STextBlock) .Text(LOCTEXT("TagNone", "None"))
```

<a id="sym-1056696"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0f02

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 461 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f0f02(TSharedPtr<FString> Str, ESelectInfo::Type)
```

Лямбда AST · строки 461–479

```
460 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
462 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
464   Если (Str)
466     Записывает в Data->TriggerName значение *Str
468   Иначе
470     Вызывает Data->TriggerName.Empty()
473   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); !Model->IsStale())
475     Вызывает Data->ReconcileDataFromNames(*Model)
476     Вызывает Data->ApplyToEngine(*Model)
```

<a id="sym-1056697"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1002

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 482 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1002()
```

Лямбда AST · строки 482–488

```
481 Захват лямбды — [WeakData = BreakpointData]
483 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
485   Возвращает FText::FromString(Data->TriggerName)
487 Возвращает LOCTEXT("SelectTag", "Select Tag")
```

<a id="sym-1056698"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1102

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 498 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1102(TSharedPtr<FString> Str)
```

Лямбда AST · строки 498–500

```
497 Захват лямбды — []
499 Возвращает SNew(STextBlock).Text(FText::FromString(*Str))
```

<a id="sym-1056699"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1202

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 502 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1202(TSharedPtr<FString> Str, ESelectInfo::Type)
```

Лямбда AST · строки 502–516

```
501 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
504 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
506   Объявляет — UE::Mass::Debug::FBreakpoint::EFilterType NewType;
507   Если (UE::Mass::Debug::FBreakpoint::StringToFilterType(*Str, NewType))
509     Записывает в Data->BreakpointInstance.FilterType значение NewType
510     Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
512       Вызывает Model->ApplyBreakpointsToCurrentEnvironment()
```

<a id="sym-1056700"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1302

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 521 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1302()
```

Лямбда AST · строки 521–527

```
520 Захват лямбды — [WeakData = BreakpointData]
522 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
524   Возвращает FText::FromString(UE::Mass::Debug::FBreakpoint::FilterTypeToString(Data->BreakpointInstance.FilterType))
526 Возвращает LOCTEXT("BreakpointInvalid", "Invalid Breakpoint")
```

<a id="sym-1056701"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1402

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 537 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1402(TSharedPtr<FString> Str)
```

Лямбда AST · строки 537–545

```
536 Захват лямбды — []
538 Если (Str)
540   Возвращает SNew(STextBlock) .Text(FText::FromString(*Str))
543 Возвращает SNew(STextBlock) .Text(LOCTEXT("QueryNone", "None"))
```

<a id="sym-1056702"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1502

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 547 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1502(TSharedPtr<FString> Str, ESelectInfo::Type)
```

Лямбда AST · строки 547–565

```
546 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
548 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
550   Если (Str)
552     Записывает в Data->FilterName значение *Str
554   Иначе
556     Вызывает Data->FilterName.Empty()
559   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
561     Вызывает Data->ReconcileDataFromNames(*Model)
562     Вызывает Model->ApplyBreakpointsToCurrentEnvironment()
```

<a id="sym-1056703"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1602

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 569 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1602()
```

Лямбда AST · строки 569–578

```
568 Захват лямбды — [WeakData = BreakpointData]
570 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
572   Если (!Data->FilterName.IsEmpty())
574     Возвращает FText::FromString(Data->FilterName)
577 Возвращает LOCTEXT("SelectQuery","Select Query")
```

<a id="sym-1056704"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1702

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 586 · function

```
SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn::__anonb3cf463f1702()
```

Лямбда AST · строки 586–599

```
585 Захват лямбды — [WeakData = BreakpointData, WeakModel = DebuggerModel]
587 Если (TSharedPtr<FMassDebuggerBreakpointData> Data = WeakData.Pin())
589   Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); !Model->IsStale())
591     Объявляет — UE::Mass::Debug::FBreakpoint* EngineBreak = FMassDebugger::FindBreakpoint(*Model->Environment->GetEntityManager(), Data->BreakpointInstance.Handle);
592     Если (EngineBreak)
594       Возвращает FText::AsNumber(EngineBreak->HitCount)
598 Возвращает FText::AsNumber(0)
```

<a id="sym-1056705"></a>

## SMassBreakpointsView::SBreakpointTableRow::Tick

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.cpp, строка 606 · function

```
void SMassBreakpointsView::SBreakpointTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Границы Ctags · строки 606–614

```
608 Вызывает SMultiColumnTableRow<TSharedPtr<FMassDebuggerBreakpointData>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
610 Если (HitCount.IsValid())
612   Вызывает HitCount->Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1056706"></a>

## SMassBreakpointsView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 21 · function

```
SMassBreakpointsView::SLATE_BEGIN_ARGS(SMassBreakpointsView)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1056707"></a>

## SMassBreakpointsView::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 24 · prototype

```
SMassBreakpointsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056708"></a>

## SMassBreakpointsView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 30 · function

```
void SMassBreakpointsView::OnRefresh()
```

Передаёт управление RefreshBreakpoints без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RefreshBreakpoints()
```

<a id="sym-1056709"></a>

## SMassBreakpointsView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 35 · function

```
void SMassBreakpointsView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1056710"></a>

## SMassBreakpointsView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 39 · function

```
void SMassBreakpointsView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1056711"></a>

## SMassBreakpointsView::SBreakpointTableRow::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 48 · function

```
SMassBreakpointsView::SBreakpointTableRow::SLATE_BEGIN_ARGS(SBreakpointTableRow)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1056712"></a>

## SMassBreakpointsView::SBreakpointTableRow::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 51 · prototype

```
SMassBreakpointsView::SBreakpointTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056713"></a>

## SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 54 · prototype

```
TSharedRef<SWidget> SMassBreakpointsView::SBreakpointTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056681)

<a id="sym-1056714"></a>

## SMassBreakpointsView::SBreakpointTableRow::Tick

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 55 · prototype

```
void SMassBreakpointsView::SBreakpointTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056705)

<a id="sym-1056715"></a>

## SMassBreakpointsView::RefreshBreakpoints

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 65 · prototype

```
void SMassBreakpointsView::RefreshBreakpoints()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056674)

<a id="sym-1056716"></a>

## SMassBreakpointsView::ClearBreakpointsClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 66 · prototype

```
FReply SMassBreakpointsView::ClearBreakpointsClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056675)

<a id="sym-1056717"></a>

## SMassBreakpointsView::SaveBreakpointsClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 67 · prototype

```
FReply SMassBreakpointsView::SaveBreakpointsClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056676)

<a id="sym-1056718"></a>

## SMassBreakpointsView::PasteBreakpointClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 68 · prototype

```
FReply SMassBreakpointsView::PasteBreakpointClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056677)

<a id="sym-1056719"></a>

## SMassBreakpointsView::NewBreakpointClicked

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 69 · prototype

```
FReply SMassBreakpointsView::NewBreakpointClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056678)

<a id="sym-1056720"></a>

## SMassBreakpointsView::OnGenerateBreakpointRow

Source/Editor/MassEntityDebugger/Private/SMassBreakpointsView.h, строка 71 · prototype

```
TSharedRef<ITableRow> SMassBreakpointsView::OnGenerateBreakpointRow(TSharedPtr<FMassDebuggerBreakpointData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056679)

<a id="sym-1056721"></a>

## FMassDebuggerCommands::FMassDebuggerCommands

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 26 · function

```
FMassDebuggerCommands::FMassDebuggerCommands()
```

AST · строки 26–28

```
27 Инициализирует — : TCommands<FMassDebuggerCommands>("MassDebugger", LOCTEXT("MassDebuggerName", "Mass Debugger"), NAME_None, "MassDebuggerStyle")
28 Пустое тело функции.
```

<a id="sym-1056722"></a>

## FMassDebuggerCommands::RegisterCommands

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 30 · function

```
void FMassDebuggerCommands::RegisterCommands()
```

AST · строки 30–33

```
32 Вызывает UI_COMMAND(RefreshData, "RecacheData", "Recache data", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1056723"></a>

## UE::Mass::Debugger::Private::IsSupportedWorldType

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 46 · function

```
bool UE::Mass::Debugger::Private::IsSupportedWorldType(const EWorldType::Type WorldType)
```

AST · строки 46–52

```
48 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::Editor || WorldType == EWorldType::PIE
```

<a id="sym-1056724"></a>

## SMassDebugger::SMassDebugger

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 65 · function

```
SMassDebugger::SMassDebugger()
```

AST · строки 65–69

```
66 Инициализирует — : SCompoundWidget(), CommandList(MakeShareable(new FUICommandList)) , DebuggerModel(MakeShareable(new FMassDebuggerModel))
68 Пустое тело функции.
```

<a id="sym-1056725"></a>

## SMassDebugger::~SMassDebugger

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 71 · function

```
SMassDebugger::~SMassDebugger()
```

AST · строки 71–78

```
73 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
74   Вызывает FMassDebugger::OnEntityManagerInitialized.Remove(OnEntityManagerInitializedHandle)
75   Вызывает FMassDebugger::OnEntityManagerDeinitialized.Remove(OnEntityManagerDeinitializedHandle)
76   Вызывает FMassDebugger::OnProcessorProviderRegistered.Remove(OnProcessorProviderRegisteredHandle)
```

<a id="sym-1056726"></a>

## SMassDebugger::IsAutoSwitchEnvironmentsEnabled

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 80 · function

```
bool SMassDebugger::IsAutoSwitchEnvironmentsEnabled()
```

Возвращает результат CVarMassDebuggerAutoSwitchToNewEnvironments.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает CVarMassDebuggerAutoSwitchToNewEnvironments.GetValueOnAnyThread()
```

<a id="sym-1056727"></a>

## SMassDebugger::Construct

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 85 · function

```
void SMassDebugger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

AST · строки 85–157

```
87 Объявляет — using namespace UE::Mass::Debugger::Private;
89 Вызывает BindDelegates()
91 Объявляет — const FMassDebuggerCommands& Commands = FMassDebuggerCommands::Get();
92 Объявляет — FUICommandList& ActionList = *CommandList;
94 Вызывает ActionList.MapAction(Commands.RefreshData , FExecuteAction::CreateSP(this, &SMassDebugger::RefreshData) , FCanExecuteAction::CreateSP(this, &SMassDebugger::CanRefreshData))
99 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(ConstructUnderMajorTab)
100 Объявляет — TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("MassDebuggerGroupName", "Mass Debugger"));
102 Вызывает TabManager->RegisterTabSpawner(ToolbarTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnToolbar)) .SetDisplayName(LOCTEXT("ToolbarTabTitle", "Toolbar")) .SetGroup(AppMenuGroup)
106 Вызывает TabManager->RegisterTabSpawner(ProcessorsTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnProcessorsTab)) .SetDisplayName(LOCTEXT("ProcessorsTabTitle", "Processors")) .SetGroup(AppMenuGroup)
110 Вызывает TabManager->RegisterTabSpawner(ProcessingGraphTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnProcessingTab)) .SetDisplayName(LOCTEXT("ProcessingTabTitle", "Processing Graphs")) .SetGroup(AppMenuGroup)
114 Вызывает TabManager->RegisterTabSpawner(FragmentsTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnFragmentsTab)) .SetDisplayName(LOCTEXT("FragmentsTabTitle", "Fragments")) .SetGroup(AppMenuGroup)
118 Вызывает TabManager->RegisterTabSpawner(ArchetypesTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnArchetypesTab)) .SetDisplayName(LOCTEXT("ArchetypesTabTitle", "Archetypes")) .SetGroup(AppMenuGroup)
122 Вызывает TabManager->RegisterTabSpawner(BreakpointsTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnBreakpointsTab)) .SetDisplayName(LOCTEXT("BreakpointsTabTitle", "Breakpoints")) .SetGroup(AppMenuGroup)
126 Вызывает TabManager->RegisterTabSpawner(EntitiesTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnEntitiesTab)) .SetDisplayName(LOCTEXT("EntitiesTabTitle", "Entities")) .SetGroup(AppMenuGroup)
130 Вызывает TabManager->RegisterTabSpawner(QueryEditorTabId, FOnSpawnTab::CreateRaw(this, &SMassDebugger::SpawnQueryEditorTab)) .SetDisplayName(LOCTEXT("QueryEditorTabTitle", "Query Editor")) .SetGroup(AppMenuGroup)
135 Объявляет — TSharedRef<FTabManager::FLayout> Layout = CreateDefaultLayout();
137 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
139 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, ConstructUnderWindow).ToSharedRef() ]
144 Вызывает TabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
156 Записывает в DebuggerModel->DebuggerWindow значение SharedThis(this).ToWeakPtr()
```

<a id="sym-1056728"></a>

## SMassDebugger::Construct::__anon816824870102

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 147 · function

```
SMassDebugger::Construct::__anon816824870102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — []
148 Если (InLayout->GetPrimaryArea().Pin().IsValid())
150   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-1056729"></a>

## SMassDebugger::CreateDefaultLayout

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 159 · function

```
TSharedRef<FTabManager::FLayout> SMassDebugger::CreateDefaultLayout()
```

AST · строки 159–207

```
161 Объявляет — using namespace UE::Mass::Debugger::Private;
162 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("MassDebuggerLayout_v1.3") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(ToolbarTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(ProcessorsTabId, ETabState::OpenedTab) ->AddTab(ProcessingGraphTabId, ETabState::OpenedTab) ->AddTab(FragmentsTabId, ETabState::OpenedTab) ->AddTab(QueryEditorTabId, ETabState::OpenedTab) ->SetForegroundTab(ProcessorsTabId.Resolve()) ) ->Split ( FTabManager::NewStack() ->AddTab(BreakpointsTabId, ETabState::OpenedTab) ->SetForegroundTab(BreakpointsTabId.Resolve()) ) ) ->Split ( FTabManager::NewStack() ->AddTab(ArchetypesTabId, ETabState::OpenedTab) ->AddTab(EntitiesTabId, ETabState::OpenedTab) ->SetForegroundTab(ArchetypesTabId.Resolve()) ) ) );
206 Возвращает Layout
```

<a id="sym-1056730"></a>

## SMassDebugger::SpawnToolbar

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 209 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnToolbar(const FSpawnTabArgs & Args)
```

AST · строки 209–285

```
211 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ShouldAutosize(true);
215 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None);
216 Вызывает ToolBarBuilder.BeginSection(TEXT("Window"))
218 Вызывает ToolBarBuilder.AddComboButton( FUIAction() , FOnGetContent::CreateSP(this, &SMassDebugger::GenerateWindowMenu) , LOCTEXT("MassDebuggerWindowMenu_Label", "Window") , LOCTEXT("MassWindowMenu_Tooltip", "Window options") , FSlateIcon() , false )
227 Вызывает ToolBarBuilder.EndSection()
228 Вызывает ToolBarBuilder.BeginSection(TEXT("Debugger"))
230 Вызывает ToolBarBuilder.AddToolBarButton(FMassDebuggerCommands::Get().RefreshData, NAME_None, LOCTEXT("RefreshData", "Refresh"), LOCTEXT("RefreshDebuggerTooltip", "Refreshes data cached by the debugger instance"))
233 Вызывает RebuildEnvironmentsList()
235 Вызывает MajorTab->SetContent( SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ToolBarBuilder.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return CVarMassDebuggerAutoSwitchToNewEnvironments.GetValueOnAnyThread() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { CVarMassDebuggerAutoSwitchToNewEnvironments->Set(NewState == ECheckBoxState::Checked, ECVF_SetByConsole); }) .ToolTipText(LOCTEXT("AutoSwitchEnvironments_Tooltip", "Automatically switch to new environments as they are registered")) [ SNew(STextBlock).Text(LOCTEXT("AutoSwitchEnvironments_Label", "Auto-Switch")) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.f) .AutoWidth() [ SAssignNew(EnvironmentComboBox, SComboBox<TSharedPtr<FMassDebuggerEnvironment>>) .OptionsSource(&EnvironmentsList) .OnGenerateWidget_Lambda([](TSharedPtr<FMassDebuggerEnvironment> Item) { check(Item); return SNew(STextBlock).Text(FText::FromString(Item->GetDisplayName())); }) .OnSelectionChanged(this, &SMassDebugger::HandleEnvironmentChanged) .ToolTipText(LOCTEXT("Environment_Tooltip", "Pick where to get the data from")) [ SAssignNew(EnvironmentComboLabel, STextBlock) .Text(LOCTEXT("PickEnvironment", "Pick Environment")) ] ] )
284 Возвращает MajorTab
```

<a id="sym-1056731"></a>

## SMassDebugger::SpawnToolbar::__anon816824870202

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 249 · function

```
SMassDebugger::SpawnToolbar::__anon816824870202()
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [this]
250 Возвращает CVarMassDebuggerAutoSwitchToNewEnvironments.GetValueOnAnyThread() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1056732"></a>

## SMassDebugger::SpawnToolbar::__anon816824870302

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 254 · function

```
SMassDebugger::SpawnToolbar::__anon816824870302(ECheckBoxState NewState)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [this]
255 Вызывает CVarMassDebuggerAutoSwitchToNewEnvironments->Set(NewState == ECheckBoxState::Checked, ECVF_SetByConsole)
```

<a id="sym-1056733"></a>

## SMassDebugger::SpawnToolbar::__anon816824870402

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 271 · function

```
SMassDebugger::SpawnToolbar::__anon816824870402(TSharedPtr<FMassDebuggerEnvironment> Item)
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — []
272 Вызывает check(Item)
273 Возвращает SNew(STextBlock).Text(FText::FromString(Item->GetDisplayName()))
```

<a id="sym-1056734"></a>

## SMassDebugger::GenerateWindowMenu

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 287 · function

```
TSharedRef<SWidget> SMassDebugger::GenerateWindowMenu()
```

AST · строки 287–312

```
289 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
291 Объявляет — FUIAction ProcessorsUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowProcessorView));
292 Объявляет — FUIAction ArchetypesUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowArchetypesView));
293 Объявляет — FUIAction ProcessingGraphsUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowProcessingGraphsView));
294 Объявляет — FUIAction FragmentsUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowFragmentsView));
295 Объявляет — FUIAction BreakpointsUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowBreakpointsView));
296 Объявляет — FUIAction EntitesUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowEntitesView));
297 Объявляет — FUIAction QueryEditorUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ShowQueryEditorView));
298 Объявляет — FUIAction ResetLayoutUIAction(FExecuteAction::CreateSP(this, &SMassDebugger::ResetLayout));
300 Вызывает MenuBuilder.BeginSection(TEXT("Tabs"))
301 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ProcessorsTabLabel", "Processors"), LOCTEXT("ProcessorsTabTooltip", "Show Processors Tab"), FSlateIcon(), ProcessorsUIAction)
302 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ArchetypesTabLabel", "Archetypes"), LOCTEXT("ArchtypesTabTooltip", "Show Archtypes Tab"), FSlateIcon(), ArchetypesUIAction)
303 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ProcessingGraphsTabLabel", "Processing Graphs"), LOCTEXT("ProcessingGraphsTabTooltip", "Show Processing Graphs Tab"), FSlateIcon(), ProcessingGraphsUIAction)
304 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("FragmentsTabLabel", "Fragments"), LOCTEXT("FragmentsTabTooltip", "Show Fragments"), FSlateIcon(), FragmentsUIAction)
305 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("BreakpointsTabLabel", "Breakpoints"), LOCTEXT("BreakpointsTabTooltip", "Show Breakpoints Tab"), FSlateIcon(), BreakpointsUIAction)
306 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("EntitiesTabLabel", "Entities"), LOCTEXT("EntitiesTabTooltip", "Show Entities Tab"), FSlateIcon(), EntitesUIAction)
307 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("QueryEditorTabLabel", "Query Editor"), LOCTEXT("QueryEditoTabTooltip", "Show Query Editor Tab"), FSlateIcon(), QueryEditorUIAction)
308 Вызывает MenuBuilder.AddSeparator()
309 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ResetLayoutLabel", "Reset Layout"), LOCTEXT("ResetLayoutTooltip", "Reset the Mass Debugger Layout"), FSlateIcon(), ResetLayoutUIAction)
311 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1056735"></a>

## SMassDebugger::OnEntityManagerInitialized

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 314 · function

```
void SMassDebugger::OnEntityManagerInitialized(const FMassEntityManager & EntityManager)
```

AST · строки 314–330

```
316 Объявляет — const UWorld* World = EntityManager.GetWorld();
317 Если (World && UE::Mass::Debugger::Private::IsSupportedWorldType(World->WorldType))
319   Объявляет — const int32 Index = EnvironmentsList.Add(MakeShareable(new FMassDebuggerEnvironment(EntityManager.AsShared())));
320   Если (EnvironmentComboBox.IsValid())
322     Вызывает EnvironmentComboBox->RefreshOptions()
323     Если (IsAutoSwitchEnvironmentsEnabled())
325       Вызывает EnvironmentComboBox->SetSelectedItem(EnvironmentsList[Index])
326       Вызывает HandleEnvironmentChanged(EnvironmentsList[Index], ESelectInfo::Type::Direct)
```

<a id="sym-1056736"></a>

## SMassDebugger::OnProcessorProviderRegistered

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 333 · function

```
void SMassDebugger::OnProcessorProviderRegistered(const FMassDebugger::FEnvironment & Environment)
```

AST · строки 333–344

```
335 Объявляет — const int32 FoundIndex = EnvironmentsList.FindLastByPredicate([WeakManager = Environment.EntityManager](const TSharedPtr<FMassDebuggerEnvironment>& TestedEnvironment) { return TestedEnvironment->EntityManager == WeakManager; });
340 Если (ensureMsgf(FoundIndex != INDEX_NONE, TEXT("We never expect OnProcessorProviderRegistered called for an Environment that has not been registered")))
342   Записывает в EnvironmentsList[FoundIndex]->ProcessorProviders значение Environment.ProcessorProviders
```

<a id="sym-1056737"></a>

## SMassDebugger::OnProcessorProviderRegistered::__anon816824870502

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 336 · function

```
SMassDebugger::OnProcessorProviderRegistered::__anon816824870502(const TSharedPtr<FMassDebuggerEnvironment>& TestedEnvironment)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [WeakManager = Environment.EntityManager]
337 Возвращает TestedEnvironment->EntityManager == WeakManager
```

<a id="sym-1056738"></a>

## SMassDebugger::OnEntityManagerDeinitialized

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 347 · function

```
void SMassDebugger::OnEntityManagerDeinitialized(const FMassEntityManager & EntityManager)
```

AST · строки 347–392

```
349 Объявляет — const UWorld* World = EntityManager.GetWorld();
350 Если (World != nullptr && UE::Mass::Debugger::Private::IsSupportedWorldType(World->WorldType) == false)
352   Завершает вызов без значения
355 Если (EntityManager.DoesSharedInstanceExist())
357   Объявляет — FMassDebuggerEnvironment InEnvironment(EntityManager.AsShared());
359   Если (EnvironmentsList.RemoveAll([&InEnvironment](const TSharedPtr<FMassDebuggerEnvironment>& Element) { return *Element.Get() == InEnvironment; }) > 0)
364     Если (DebuggerModel->IsCurrentEnvironment(InEnvironment))
366       Вызывает DebuggerModel->MarkAsStale()
367       Вызывает EnvironmentComboLabel->SetText(DebuggerModel->GetDisplayName())
371 Иначе
375   Если (EnvironmentsList.RemoveAll([](const TSharedPtr<FMassDebuggerEnvironment>& Element) { check(Element); return Element.Get()->EntityManager.IsValid() == false; }) > 0)
381     Если (DebuggerModel->IsCurrentEnvironmentValid() == false)
383       Вызывает DebuggerModel->MarkAsStale()
384       Вызывает EnvironmentComboLabel->SetText(DebuggerModel->GetDisplayName())
388 Если (EnvironmentComboBox.IsValid())
390   Вызывает EnvironmentComboBox->RefreshOptions()
```

<a id="sym-1056739"></a>

## SMassDebugger::OnEntityManagerDeinitialized::__anon816824870602

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 360 · function

```
SMassDebugger::OnEntityManagerDeinitialized::__anon816824870602(const TSharedPtr<FMassDebuggerEnvironment>& Element)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [&InEnvironment]
361 Возвращает *Element.Get() == InEnvironment
```

<a id="sym-1056740"></a>

## SMassDebugger::OnEntityManagerDeinitialized::__anon816824870702

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 376 · function

```
SMassDebugger::OnEntityManagerDeinitialized::__anon816824870702(const TSharedPtr<FMassDebuggerEnvironment>& Element)
```

Лямбда AST · строки 376–379

```
375 Захват лямбды — []
377 Вызывает check(Element)
378 Возвращает Element.Get()->EntityManager.IsValid() == false
```

<a id="sym-1056741"></a>

## SMassDebugger::HandleEnvironmentChanged

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 394 · function

```
void SMassDebugger::HandleEnvironmentChanged(TSharedPtr<FMassDebuggerEnvironment> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 394–398

```
396 Вызывает DebuggerModel->SetEnvironment(Item)
397 Вызывает EnvironmentComboLabel->SetText(DebuggerModel->GetDisplayName())
```

<a id="sym-1056742"></a>

## SMassDebugger::RebuildEnvironmentsList

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 400 · function

```
void SMassDebugger::RebuildEnvironmentsList()
```

AST · строки 400–417

```
402 Вызывает EnvironmentsList.Reset()
403 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
404   Перебор — for (const FMassDebugger::FEnvironment& Environment : FMassDebugger::GetEnvironments())
406     Если (const FMassEntityManager* EntityManagerPtr = Environment.EntityManager.Pin().Get())
408       Объявляет — const UWorld* World = EntityManagerPtr->GetWorld();
409       Если (World == nullptr || UE::Mass::Debugger::Private::IsSupportedWorldType(World->WorldType))
411         Вызывает EnvironmentsList.Add(MakeShareable(new FMassDebuggerEnvironment(EntityManagerPtr->AsShared())))
412         Записывает в EnvironmentsList.Last()->ProcessorProviders значение Environment.ProcessorProviders
```

<a id="sym-1056743"></a>

## SMassDebugger::SpawnProcessorsTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 419 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnProcessorsTab(const FSpawnTabArgs & Args)
```

AST · строки 419–428

```
421 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
424 Объявляет — TSharedPtr<SWidget> TabContent = SNew(SMassProcessorsView, DebuggerModel);
425 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
427 Возвращает MajorTab
```

<a id="sym-1056744"></a>

## SMassDebugger::SpawnProcessingTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 430 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnProcessingTab(const FSpawnTabArgs & Args)
```

AST · строки 430–439

```
432 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
435 Объявляет — TSharedPtr<SWidget> TabContent = SNew(SMassProcessingView, DebuggerModel);
436 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
438 Возвращает MajorTab
```

<a id="sym-1056745"></a>

## SMassDebugger::SpawnFragmentsTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 441 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnFragmentsTab(const FSpawnTabArgs & Args)
```

AST · строки 441–450

```
443 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
446 Объявляет — TSharedPtr<SWidget> TabContent = SNew(UE::MassDebugger::FragmentsView::SFragmentsView, DebuggerModel);
447 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
449 Возвращает MajorTab
```

<a id="sym-1056746"></a>

## SMassDebugger::SpawnArchetypesTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 452 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnArchetypesTab(const FSpawnTabArgs & Args)
```

AST · строки 452–461

```
454 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
457 Объявляет — TSharedPtr<SWidget> TabContent = SNew(SMassArchetypesView, DebuggerModel);
458 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
460 Возвращает MajorTab
```

<a id="sym-1056747"></a>

## SMassDebugger::SpawnBreakpointsTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 463 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnBreakpointsTab(const FSpawnTabArgs & Args)
```

AST · строки 463–472

```
465 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
468 Объявляет — TSharedPtr<SWidget> TabContent = SNew(SMassBreakpointsView, DebuggerModel);
469 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
471 Возвращает MajorTab
```

<a id="sym-1056748"></a>

## SMassDebugger::SpawnEntitiesTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 474 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnEntitiesTab(const FSpawnTabArgs & Args)
```

AST · строки 474–483

```
476 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
479 Объявляет — TSharedPtr<SWidget> TabContent = SNew(SMassEntitiesView, DebuggerModel, 0);
480 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
482 Возвращает MajorTab
```

<a id="sym-1056749"></a>

## SMassDebugger::SpawnQueryEditorTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 485 · function

```
TSharedRef<SDockTab> SMassDebugger::SpawnQueryEditorTab(const FSpawnTabArgs & Args)
```

AST · строки 485–494

```
487 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab);
490 Объявляет — TSharedPtr<SWidget> TabContent = SNew(UE::MassDebugger::SQueryEditorView, DebuggerModel);
491 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
493 Возвращает MajorTab
```

<a id="sym-1056750"></a>

## SMassDebugger::CanRefreshData

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 496 · function

```
bool SMassDebugger::CanRefreshData()
```

Возвращает результат DebuggerModel->HasEnvironmentSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает DebuggerModel->HasEnvironmentSelected()
```

<a id="sym-1056751"></a>

## SMassDebugger::RefreshData

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 501 · function

```
void SMassDebugger::RefreshData()
```

AST · строки 501–509

```
503 Если (DebuggerModel->IsStale() && EnvironmentComboBox.IsValid() && EnvironmentComboLabel.IsValid())
505   Вызывает EnvironmentComboBox->RefreshOptions()
506   Вызывает EnvironmentComboLabel->SetText(LOCTEXT("PickEnvironment", "Pick Environment"))
508 Вызывает DebuggerModel->RefreshAll()
```

<a id="sym-1056752"></a>

## SMassDebugger::ShowProcessorView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 511 · function

```
void SMassDebugger::ShowProcessorView() const
```

AST · строки 511–514

```
513 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::ProcessorsTabId.Resolve())
```

<a id="sym-1056753"></a>

## SMassDebugger::ShowArchetypesView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 516 · function

```
void SMassDebugger::ShowArchetypesView() const
```

AST · строки 516–519

```
518 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::ArchetypesTabId.Resolve())
```

<a id="sym-1056754"></a>

## SMassDebugger::ShowBreakpointsView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 521 · function

```
void SMassDebugger::ShowBreakpointsView() const
```

AST · строки 521–524

```
523 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::BreakpointsTabId.Resolve())
```

<a id="sym-1056755"></a>

## SMassDebugger::ShowProcessingGraphsView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 526 · function

```
void SMassDebugger::ShowProcessingGraphsView() const
```

AST · строки 526–529

```
528 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::ProcessingGraphTabId.Resolve())
```

<a id="sym-1056756"></a>

## SMassDebugger::ShowFragmentsView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 531 · function

```
void SMassDebugger::ShowFragmentsView() const
```

AST · строки 531–534

```
533 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::FragmentsTabId.Resolve())
```

<a id="sym-1056757"></a>

## SMassDebugger::ShowEntitesView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 536 · function

```
void SMassDebugger::ShowEntitesView() const
```

AST · строки 536–539

```
538 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::EntitiesTabId.Resolve())
```

<a id="sym-1056758"></a>

## SMassDebugger::ShowQueryEditorView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 541 · function

```
void SMassDebugger::ShowQueryEditorView() const
```

AST · строки 541–544

```
543 Вызывает TabManager->TryInvokeTab(UE::Mass::Debugger::Private::QueryEditorTabId.Resolve())
```

<a id="sym-1056759"></a>

## SMassDebugger::ResetLayout

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 546 · function

```
void SMassDebugger::ResetLayout()
```

AST · строки 546–554

```
548 Объявляет — TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
549 Если (Window.IsValid())
551   Вызывает ChildSlot.DetachWidget()
552   Вызывает ChildSlot.AttachWidget(TabManager->RestoreFrom(CreateDefaultLayout(), Window).ToSharedRef())
```

<a id="sym-1056760"></a>

## SMassDebugger::ShowSelectedView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 556 · function

```
void SMassDebugger::ShowSelectedView() const
```

AST · строки 556–559

```
557 Пустое тело функции.
```

<a id="sym-1056761"></a>

## SMassDebugger::BindDelegates

Source/Editor/MassEntityDebugger/Private/SMassDebugger.cpp, строка 561 · function

```
void SMassDebugger::BindDelegates()
```

AST · строки 561–568

```
563 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
564   Записывает в OnEntityManagerInitializedHandle значение FMassDebugger::OnEntityManagerInitialized.AddRaw(this, &SMassDebugger::OnEntityManagerInitialized)
565   Записывает в OnEntityManagerDeinitializedHandle значение FMassDebugger::OnEntityManagerDeinitialized.AddRaw(this, &SMassDebugger::OnEntityManagerDeinitialized)
566   Записывает в OnProcessorProviderRegisteredHandle значение FMassDebugger::OnProcessorProviderRegistered.AddRaw(this, &SMassDebugger::OnProcessorProviderRegistered)
```

<a id="sym-1056762"></a>

## FMassDebuggerCommands::FMassDebuggerCommands

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 19 · prototype

```
FMassDebuggerCommands::FMassDebuggerCommands()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056721)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1056763"></a>

## FMassDebuggerCommands::RegisterCommands

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 23 · prototype

```
void FMassDebuggerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056722)

Комментарий исходника

```
TCommands interface
```

<a id="sym-1056764"></a>

## SMassDebuggerTab::SupportsKeyboardFocus

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 32 · function

```
bool SMassDebuggerTab::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1056765"></a>

## SMassDebugger::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 39 · function

```
SMassDebugger::SLATE_BEGIN_ARGS(SMassDebugger)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1056766"></a>

## SMassDebugger::SMassDebugger

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 45 · prototype

```
SMassDebugger::SMassDebugger()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056724)

<a id="sym-1056767"></a>

## SMassDebugger::~SMassDebugger

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 46 · prototype

```
SMassDebugger::~SMassDebugger()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056725)

<a id="sym-1056768"></a>

## SMassDebugger::Construct

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 55 · prototype

```
void SMassDebugger::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056727)

Комментарий исходника

```
Constructs the application.

@param InArgs The Slate argument list.
@param ConstructUnderMajorTab The major tab which will contain the debugger
@param ConstructUnderWindow The window in which this widget is being constructed.
```

<a id="sym-1056769"></a>

## SMassDebugger::SupportsKeyboardFocus

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 57 · function

```
bool SMassDebugger::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1056770"></a>

## SMassDebugger::ShowProcessorView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 59 · prototype

```
void SMassDebugger::ShowProcessorView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056752)

<a id="sym-1056771"></a>

## SMassDebugger::ShowArchetypesView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 60 · prototype

```
void SMassDebugger::ShowArchetypesView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056753)

<a id="sym-1056772"></a>

## SMassDebugger::ShowBreakpointsView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 61 · prototype

```
void SMassDebugger::ShowBreakpointsView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056754)

<a id="sym-1056773"></a>

## SMassDebugger::ShowProcessingGraphsView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 62 · prototype

```
void SMassDebugger::ShowProcessingGraphsView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056755)

<a id="sym-1056774"></a>

## SMassDebugger::ShowFragmentsView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 63 · prototype

```
void SMassDebugger::ShowFragmentsView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056756)

<a id="sym-1056775"></a>

## SMassDebugger::ShowEntitesView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 64 · prototype

```
void SMassDebugger::ShowEntitesView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056757)

<a id="sym-1056776"></a>

## SMassDebugger::ResetLayout

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 65 · prototype

```
void SMassDebugger::ResetLayout()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056759)

<a id="sym-1056777"></a>

## SMassDebugger::ShowSelectedView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 66 · prototype

```
void SMassDebugger::ShowSelectedView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056760)

<a id="sym-1056778"></a>

## SMassDebugger::ShowQueryEditorView

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 67 · prototype

```
void SMassDebugger::ShowQueryEditorView() const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056758)

<a id="sym-1056779"></a>

## SMassDebugger::IsAutoSwitchEnvironmentsEnabled

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 69 · prototype

```
bool SMassDebugger::IsAutoSwitchEnvironmentsEnabled()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056726)

<a id="sym-1056780"></a>

## SMassDebugger::SpawnToolbar

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 72 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnToolbar(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056730)

<a id="sym-1056781"></a>

## SMassDebugger::SpawnProcessorsTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 73 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnProcessorsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056743)

<a id="sym-1056782"></a>

## SMassDebugger::SpawnProcessingTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 74 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnProcessingTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056744)

<a id="sym-1056783"></a>

## SMassDebugger::SpawnFragmentsTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 75 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnFragmentsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056745)

<a id="sym-1056784"></a>

## SMassDebugger::SpawnArchetypesTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 76 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnArchetypesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056746)

<a id="sym-1056785"></a>

## SMassDebugger::SpawnBreakpointsTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 77 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnBreakpointsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056747)

<a id="sym-1056786"></a>

## SMassDebugger::SpawnEntitiesTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 78 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnEntitiesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056748)

<a id="sym-1056787"></a>

## SMassDebugger::SpawnQueryEditorTab

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 79 · prototype

```
TSharedRef<SDockTab> SMassDebugger::SpawnQueryEditorTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056749)

<a id="sym-1056788"></a>

## SMassDebugger::CreateDefaultLayout

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 81 · prototype

```
TSharedRef<FTabManager::FLayout> SMassDebugger::CreateDefaultLayout()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056729)

<a id="sym-1056789"></a>

## SMassDebugger::GenerateWindowMenu

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 82 · prototype

```
TSharedRef<SWidget> SMassDebugger::GenerateWindowMenu()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056734)

<a id="sym-1056790"></a>

## SMassDebugger::BindDelegates

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 84 · prototype

```
void SMassDebugger::BindDelegates()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056761)

<a id="sym-1056791"></a>

## SMassDebugger::OnEntityManagerInitialized

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 85 · prototype

```
void SMassDebugger::OnEntityManagerInitialized(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056735)

<a id="sym-1056792"></a>

## SMassDebugger::OnEntityManagerDeinitialized

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 86 · prototype

```
void SMassDebugger::OnEntityManagerDeinitialized(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056738)

<a id="sym-1056793"></a>

## SMassDebugger::HandleEnvironmentChanged

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 87 · prototype

```
void SMassDebugger::HandleEnvironmentChanged(TSharedPtr<FMassDebuggerEnvironment> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056741)

<a id="sym-1056794"></a>

## SMassDebugger::RebuildEnvironmentsList

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 88 · prototype

```
void SMassDebugger::RebuildEnvironmentsList()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056742)

<a id="sym-1056795"></a>

## SMassDebugger::CanRefreshData

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 90 · prototype

```
bool SMassDebugger::CanRefreshData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056750)

<a id="sym-1056796"></a>

## SMassDebugger::RefreshData

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 91 · prototype

```
void SMassDebugger::RefreshData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056751)

<a id="sym-1056797"></a>

## SMassDebugger::OnProcessorProviderRegistered

Source/Editor/MassEntityDebugger/Private/SMassDebugger.h, строка 94 · prototype

```
void SMassDebugger::OnProcessorProviderRegistered(const FMassDebugger::FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056736)

<a id="sym-1056798"></a>

## SMassDebuggerViewBase::~SMassDebuggerViewBase

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.cpp, строка 9 · function

```
SMassDebuggerViewBase::~SMassDebuggerViewBase()
```

AST · строки 9–17

```
11 Если (DebuggerModel)
13   Вызывает DebuggerModel->OnRefreshDelegate.Remove(OnRefreshHandle)
14   Вызывает DebuggerModel->OnProcessorsSelectedDelegate.Remove(OnProcessorsSelectedHandle)
15   Вызывает DebuggerModel->OnArchetypesSelectedDelegate.Remove(OnArchetypesSelectedHandle)
```

<a id="sym-1056799"></a>

## SMassDebuggerViewBase::Initialize

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.cpp, строка 19 · function

```
void SMassDebuggerViewBase::Initialize(TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 19–26

```
21 Записывает в DebuggerModel значение InDebuggerModel
23 Записывает в OnRefreshHandle значение DebuggerModel->OnRefreshDelegate.AddRaw(this, &SMassDebuggerViewBase::OnRefresh)
24 Записывает в OnProcessorsSelectedHandle значение DebuggerModel->OnProcessorsSelectedDelegate.AddRaw(this, &SMassDebuggerViewBase::OnProcessorsSelected)
25 Записывает в OnArchetypesSelectedHandle значение DebuggerModel->OnArchetypesSelectedDelegate.AddRaw(this, &SMassDebuggerViewBase::OnArchetypesSelected)
```

<a id="sym-1056800"></a>

## SMassDebuggerViewBase::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.h, строка 14 · function

```
SMassDebuggerViewBase::SLATE_BEGIN_ARGS(SMassDebuggerViewBase)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1056801"></a>

## SMassDebuggerViewBase::~SMassDebuggerViewBase

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.h, строка 17 · prototype

```
SLATE_END_ARGS () SMassDebuggerViewBase::~SMassDebuggerViewBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1056802"></a>

## SMassDebuggerViewBase::Initialize

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.h, строка 20 · prototype

```
void SMassDebuggerViewBase::Initialize(TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056799)

<a id="sym-1056803"></a>

## SMassDebuggerViewBase::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.h, строка 22 · prototype

```
void SMassDebuggerViewBase::OnRefresh()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056804"></a>

## SMassDebuggerViewBase::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.h, строка 23 · prototype

```
void SMassDebuggerViewBase::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056805"></a>

## SMassDebuggerViewBase::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassDebuggerViewBase.h, строка 24 · prototype

```
void SMassDebuggerViewBase::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1056806"></a>

## SMassEntitiesList::Construct

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 39 · function

```
void SMassEntitiesList::Construct(const SMassEntitiesList::FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 39–74

```
41 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
42   Записывает в FragmentSelectBox значение SNew(SBox)
44   Записывает в DebuggerModel значение InDebuggerModel
46   Операция — ChildSlot [ SNew(SBorder) .Padding(5.0f) [ SAssignNew(TreeView, STreeView<EntitiesTableRowPtr>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&GridRows) .OnGetChildren(this, &SMassEntitiesList::TreeView_OnGetChildren) .OnGenerateRow(this, &SMassEntitiesList::TreeView_OnGenerateRow) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] ]
64   Вызывает UpdateTreeColumns()
65   Вызывает SetEntities(InArgs._Entities)
67   Ветка препроцессора — #else
68     Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("MassEntityDebuggingNotEnabled", "Mass Entity Debugging Not Enabled for this configuration")) ]
```

<a id="sym-1056807"></a>

## SMassEntitiesList::BuildGrid

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 77 · function

```
void SMassEntitiesList::BuildGrid()
```

AST · строки 77–83

```
79 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
80   Вызывает PopulateGridColumns()
81   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-1056808"></a>

## SMassEntitiesList::AddPropertyRecursive

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 85 · function

```
void SMassEntitiesList::AddPropertyRecursive(TSharedPtr<SHorizontalBox> HBox,TSharedPtr<SVerticalBox> VBox,TSharedPtr<IPropertyHandle> Prop,bool bShowName)
```

AST · строки 85–153

```
87 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
88   Объявляет — uint32 NumChildren = 0;
89   Вызывает Prop->GetNumChildren(NumChildren)
90   Если (NumChildren > 0)
92     Записывает в VBox значение SNew(SVerticalBox)
93     Операция — HBox->AddSlot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Top) [ VBox.ToSharedRef() ]
100     Если (bShowName)
102       Операция — VBox->AddSlot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Top) [ Prop->CreatePropertyNameWidget() ]
111     Цикл — for (uint32 i = 0; i < NumChildren; i++)
113       Вызывает AddPropertyRecursive(HBox, VBox, Prop->GetChildHandle(i), true)
116   Иначе
118     Если (bShowName)
120       Операция — VBox->AddSlot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Top) [ Prop->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Top) [ Prop->CreatePropertyValueWidget() ] ]
142     Иначе
144       Операция — VBox->AddSlot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Top) [ Prop->CreatePropertyValueWidget() ]
```

<a id="sym-1056809"></a>

## SMassEntitiesList::SetEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 155 · function

```
void SMassEntitiesList::SetEntities(const TArray<FMassEntityHandle> & InEntities)
```

AST · строки 155–214

```
157 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
159   Вызывает AvailableFragmentNames.Reset()
161   Вызывает AvailableFragmentNames.Append(SelectedFragmentNames)
163   Вызывает GridRows.Reset()
164   Вызывает GridRows.SetNum(InEntities.Num(), EAllowShrinking::No)
166   Если (DebuggerModel.IsValid() && DebuggerModel->Environment.IsValid() && DebuggerModel->Environment->EntityManager.IsValid())
168     Объявляет — const FMassEntityManager& EntityManager = *(DebuggerModel->Environment->EntityManager.Pin());
169     Объявляет — TSet<FMassArchetypeHandle> SearchedArchetypes;
170     Объявляет — const TWeakPtr<SMassEntitiesList> WeakThisPtr = StaticCastWeakPtr<SMassEntitiesList>(AsWeak());
172     Цикл — for (int i = 0; i < InEntities.Num(); i++)
174       Если (!GridRows[i].IsValid())
176         Записывает в GridRows[i] значение MakeShared<FGridRow>()
178       Объявляет — const FMassEntityHandle& Entity = InEntities[i];
179       Записывает в GridRows[i]->Entity значение Entity
180       Записывает в GridRows[i]->EntitiesList значение WeakThisPtr
182       Объявляет — FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntity(Entity);
184       Если (ArchetypeHandle.IsValid() && !SearchedArchetypes.Contains(ArchetypeHandle))
186         Вызывает SearchedArchetypes.Add(ArchetypeHandle)
187         Вызывает EntityManager.ForEachArchetypeFragmentType(ArchetypeHandle, [this](const UScriptStruct* FragmentType) { AvailableFragmentNames.AddUnique(FragmentType->GetFName()); })
192         Объявляет — const FMassArchetypeSharedFragmentValues& SharedFragments = FMassDebugger::GetSharedFragmentValues(EntityManager, Entity);
193         Объявляет — const TArray<FConstSharedStruct>& ConstSharedStructs = SharedFragments.GetConstSharedFragments();
194         Объявляет — const TArray<FSharedStruct>& SharedStructs = SharedFragments.GetSharedFragments();
196         Перебор — for (const FSharedStruct& SharedStruct : SharedStructs)
198           Вызывает AvailableFragmentNames.AddUnique(SharedStruct.GetScriptStruct()->GetFName())
201         Перебор — for (const FConstSharedStruct& ConstSharedStruct : ConstSharedStructs)
203           Вызывает AvailableFragmentNames.AddUnique(ConstSharedStruct.GetScriptStruct()->GetFName())
209   Вызывает AvailableFragmentNames.Sort([](const FName& A, const FName& B) { return A.Compare(B) < 0; })
211   Вызывает CreateFragmentSelectDropdown()
212   Вызывает BuildGrid()
```

<a id="sym-1056810"></a>

## SMassEntitiesList::SetEntities::__anon46b56ea30102

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 188 · function

```
SMassEntitiesList::SetEntities::__anon46b56ea30102(const UScriptStruct* FragmentType)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this]
189 Вызывает AvailableFragmentNames.AddUnique(FragmentType->GetFName())
```

<a id="sym-1056811"></a>

## SMassEntitiesList::SetEntities::__anon46b56ea30202

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 209 · function

```
SMassEntitiesList::SetEntities::__anon46b56ea30202(const FName& A, const FName& B)
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Возвращает A.Compare(B) < 0
```

<a id="sym-1056812"></a>

## FindPropertyHandle

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 216 · function

```
TSharedPtr<IPropertyHandle> FindPropertyHandle(const FProperty * Property,TArray<TSharedRef<IDetailTreeNode>> & NodesToSearch)
```

AST · строки 216–237

```
218 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
219   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
220   Цикл с условием — while (NodesToSearch.Num() > 0)
222     Объявляет — TSharedRef<IDetailTreeNode> CurNode = NodesToSearch.Pop(EAllowShrinking::No);
223     Если (CurNode->GetNodeType() == EDetailNodeType::Item)
225       Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = CurNode->CreatePropertyHandle();
226       Если (PropertyHandle.IsValid() && PropertyHandle->GetProperty() == Property)
228         Возвращает PropertyHandle
232     Вызывает CurNode->GetChildren(Children, true)
233     Вызывает NodesToSearch.Append(Children)
236 Возвращает nullptr
```

<a id="sym-1056813"></a>

## SMassEntitiesList::RefreshFragmentData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 239 · function

```
void SMassEntitiesList::RefreshFragmentData()
```

AST · строки 239–297

```
241 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
242   Если (DebuggerModel.IsValid() && !DebuggerModel->IsStale())
244     Объявляет — const FMassEntityManager& EntityManager = *(DebuggerModel->Environment->EntityManager.Pin());
246     Перебор — for (EntitiesTableRowPtr& RowPtr : GridRows)
248       Если (RowPtr.IsValid())
250         Объявляет — FGridRow& Row = *RowPtr;
252         Перебор — for (FGridRow::FFragmentInfo& Info : Row.FragmentInfo)
254           Если (UE::Mass::IsA<FMassFragment>(Info.StructType))
256             Если (Info.StructData)
258               Вызывает FMassDebugger::GetFragmentData(EntityManager, Info.StructType, Row.Entity, Info.StructData)
260             Иначе
262               Записывает в Info.StructData значение FMassDebugger::GetFragmentData(EntityManager, Info.StructType, Row.Entity)
265           Иначе
265             Если (UE::Mass::IsA<FMassSharedFragment>(Info.StructType))
267               Если (Info.StructData)
269                 Вызывает FMassDebugger::GetSharedFragmentData(EntityManager, Info.StructType, Row.Entity, Info.StructData)
271               Иначе
273                 Записывает в Info.StructData значение FMassDebugger::GetSharedFragmentData(EntityManager, Info.StructType, Row.Entity)
277             Иначе
277               Если (UE::Mass::IsA<FMassConstSharedFragment>(Info.StructType))
279                 Если (Info.StructData)
281                   Вызывает FMassDebugger::GetConstSharedFragmentData(EntityManager, Info.StructType, Row.Entity, Info.StructData)
283                 Иначе
285                   Записывает в Info.StructData значение FMassDebugger::GetConstSharedFragmentData(EntityManager, Info.StructType, Row.Entity)
288               Иначе
290                 Вызывает ensureMsgf(false, TEXT("Invalid entity data type(%s)"), *Info.StructType->GetDisplayNameText().ToString())
```

<a id="sym-1056814"></a>

## SMassEntitiesList::PopulateGridColumns

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 299 · function

```
void SMassEntitiesList::PopulateGridColumns()
```

AST · строки 299–335

```
301 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
302   Вызывает Columns.Reset()
303   Вызывает ColumnIndexByID.Reset()
305   Перебор — for (FName FragmentName : SelectedFragmentNames)
307     Объявляет — const UScriptStruct* FragmentStructType = FMassDebugger::GetFragmentTypeFromName(FragmentName);
308     Если (!FragmentStructType)
310       Переходит к следующей итерации — continue;
313     Объявляет — FMassEntitiesListColumn& Column = Columns.AddDefaulted_GetRef();
314     Записывает в Column.ColumnID значение FName(FragmentStructType->GetName())
315     Записывает в Column.StructType значение FragmentStructType
316     Записывает в Column.ColumnLabel значение FragmentStructType->GetName()
317     Вызывает ColumnIndexByID.Add(Column.ColumnID, Columns.Num() - 1)
319     Цикл — for (TFieldIterator<FProperty> It(FragmentStructType); It; ++It)
321       Объявляет — FProperty* Property = *It;
323       Объявляет — FMassEntitiesListColumn& PropertyColumn = Columns.AddDefaulted_GetRef();
324       Записывает в PropertyColumn.StructType значение FragmentStructType
325       Записывает в PropertyColumn.Property значение Property
326       Записывает в PropertyColumn.ColumnID значение FName(FString::Printf(TEXT("%s_%s"), *FragmentStructType->GetName(), *Property->GetName()))
327       Записывает в PropertyColumn.ColumnLabel значение Property->GetName()
328       Вызывает ColumnIndexByID.Add(PropertyColumn.ColumnID, Columns.Num() - 1)
332   Вызывает UpdateTreeColumns()
```

<a id="sym-1056815"></a>

## SMassEntitiesList::OnClearAllSelectedFragmentsClicked

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 337 · function

```
FReply SMassEntitiesList::OnClearAllSelectedFragmentsClicked()
```

AST · строки 337–343

```
339 Вызывает SelectedFragmentTypes.Reset()
340 Вызывает SelectedFragmentNames.Reset()
341 Вызывает BuildGrid()
342 Возвращает FReply::Handled()
```

<a id="sym-1056816"></a>

## SMassEntitiesList::OnFragmentCheckStateChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 345 · function

```
void SMassEntitiesList::OnFragmentCheckStateChanged(ECheckBoxState NewState,FName FragmentName)
```

AST · строки 345–372

```
347 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
348   Объявляет — const bool bIsChecked = (NewState == ECheckBoxState::Checked);
349   Если (bIsChecked)
351     Вызывает SelectedFragmentNames.AddUnique(FragmentName)
352     Вызывает SelectedFragmentNames.Sort([](const FName& A, const FName& B) { return A.Compare(B) < 0; })
354   Иначе
356     Вызывает SelectedFragmentNames.Remove(FragmentName)
359   Вызывает SelectedFragmentTypes.Reset(SelectedFragmentNames.Num())
360   Перебор — for (FName SelectedFragmentName : SelectedFragmentNames)
362     Вызывает SelectedFragmentTypes.Add(FMassDebugger::GetFragmentTypeFromName(SelectedFragmentName))
365   Перебор — for (EntitiesTableRowPtr& Row : GridRows)
367     Записывает в Row->bDirty значение true
370   Вызывает BuildGrid()
```

<a id="sym-1056817"></a>

## SMassEntitiesList::OnFragmentCheckStateChanged::__anon46b56ea30302

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 352 · function

```
SMassEntitiesList::OnFragmentCheckStateChanged::__anon46b56ea30302(const FName& A, const FName& B)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — []
352 Возвращает A.Compare(B) < 0
```

<a id="sym-1056818"></a>

## SMassEntitiesList::GetFragmentCheckState

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 374 · function

```
ECheckBoxState SMassEntitiesList::GetFragmentCheckState(FName FragmentName) const
```

AST · строки 374–381

```
376 Если (SelectedFragmentNames.Contains(FragmentName))
378   Возвращает ECheckBoxState::Checked
380 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1056819"></a>

## SMassEntitiesList::CreateFragmentSelectDropdown

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 383 · function

```
void SMassEntitiesList::CreateFragmentSelectDropdown()
```

AST · строки 383–447

```
385 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
386   Объявляет — TSharedPtr<SVerticalBox> DropdownContent = SNew(SVerticalBox);
388   Операция — DropdownContent->AddSlot() .AutoHeight() .Padding(5.0f) [ SNew(SButton) .Text(LOCTEXT("ClearAll", "Clear All")) .OnClicked(FOnClicked::CreateSP(this, &SMassEntitiesList::OnClearAllSelectedFragmentsClicked)) ]
397   Объявляет — TSharedPtr<SScrollBox> FragmentScrollBox = SNew(SScrollBox);
398   Операция — DropdownContent->AddSlot() .FillHeight(1.) .Padding(5.0f) [ FragmentScrollBox.ToSharedRef() ]
405   Объявляет — TSharedPtr<SVerticalBox> FragmentList = SNew(SVerticalBox);
406   Операция — FragmentScrollBox->AddSlot() [ FragmentList.ToSharedRef() ]
411   Перебор — for (const FName& FragmentName : AvailableFragmentNames)
413     Операция — FragmentList->AddSlot() .AutoHeight() .Padding(5.0f) [ SNew(SCheckBox) .OnCheckStateChanged(FOnCheckStateChanged::CreateSP(this, &SMassEntitiesList::OnFragmentCheckStateChanged, FragmentName)) .IsChecked(TAttribute<ECheckBoxState>::CreateSP(this, &SMassEntitiesList::GetFragmentCheckState, FragmentName)) .Content() [ SNew(STextBlock).Text(FText::FromName(FragmentName)) ] ]
427   Объявляет — TSharedRef<SComboButton> FragmentsButton = SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Select Fragments"))) ] .MenuContent() [ SNew(SBox) [ DropdownContent.ToSharedRef() ] ] .ComboButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ForegroundColor(FCoreStyle::Get().GetSlateColor("InvertedForeground")) .ContentPadding(FMargin(5.0f));
445   Вызывает FragmentSelectBox->SetContent(FragmentsButton)
```

<a id="sym-1056820"></a>

## SMassEntitiesList::RefreshEntityData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 449 · function

```
void SMassEntitiesList::RefreshEntityData()
```

Передаёт управление RefreshFragmentData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает RefreshFragmentData()
```

<a id="sym-1056821"></a>

## SMassEntitiesList::Tick

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 454 · function

```
void SMassEntitiesList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 454–461

```
456 Если (bAutoUpdateEntityData)
458   Вызывает RefreshEntityData()
460 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1056822"></a>

## SMassEntitiesList::UpdateTreeColumns

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 463 · function

```
void SMassEntitiesList::UpdateTreeColumns()
```

AST · строки 463–553

```
465 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
467   Объявляет — const TIndirectArray<SHeaderRow::FColumn>& TreeColumns = TreeViewHeaderRow->GetColumns();
468   Объявляет — bool Changed = false;
470   Если (TreeColumns.Num() == 0)
472     Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
473     Операция — ColumnArgs .ColumnId(UE::MassDebugger::EntitiesList::Private::ColumnHandle.Resolve()) .DefaultLabel(LOCTEXT("MassEntityHandle", "Entity Handle")) .ToolTipText(LOCTEXT("MassEntityHandle", "Entity Handle")) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .SortMode(this, &SMassEntitiesList::GetColumnSortMode, UE::MassDebugger::EntitiesList::Private::ColumnHandle.Resolve()) .OnSort(this, &SMassEntitiesList::OnColumnSortModeChanged) .FillWidth(100.f) .FillSized(100.f) .HeaderContent() [ SNew(SBox) .Padding(FMargin(3.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MassEntityHandle", "Entity Handle")) ] ]
495     Вызывает TreeViewHeaderRow->AddColumn(ColumnArgs)
496     Записывает в Changed значение true
499   Цикл — for (int i = 0; i < Columns.Num(); i++)
501     Объявляет — FMassEntitiesListColumn& Column = Columns[i];
502     Объявляет — int TreeViewColumnIndex = i + 1;
504     Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
505     Операция — ColumnArgs .ColumnId(Column.ColumnID) .DefaultLabel(FText::FromString(*Column.ColumnLabel)) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(EColumnSortMode::Ascending) .FillWidth(100.f) .HeaderContent() [ SNew(SBox) .Padding(FMargin(3.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(*Column.ColumnLabel)) ] ]
525     Если (TreeColumns.Num() > TreeViewColumnIndex)
527       Если (TreeColumns[TreeViewColumnIndex].ColumnId != Column.ColumnID)
530         Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, TreeViewColumnIndex)
531         Записывает в Changed значение true
534     Иначе
536       Вызывает TreeViewHeaderRow->AddColumn(ColumnArgs)
537       Записывает в Changed значение true
542   Цикл — for (int i = TreeColumns.Num() - 1; i >= (Columns.Num() + 1); i--)
544     Вызывает TreeViewHeaderRow->RemoveColumn(TreeColumns[i].ColumnId)
545     Записывает в Changed значение true
548   Если (Changed)
550     Вызывает TreeView->RebuildList()
```

<a id="sym-1056823"></a>

## SMassEntitiesList::GetColumnSortMode

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 555 · function

```
EColumnSortMode::Type SMassEntitiesList::GetColumnSortMode(FName ColumnId) const
```

AST · строки 555–563

```
557 Если (ColumnId != UE::MassDebugger::EntitiesList::Private::ColumnHandle)
559   Возвращает EColumnSortMode::None
562 Возвращает bSortAscending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
```

<a id="sym-1056824"></a>

## SMassEntitiesList::OnColumnSortModeChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 565 · function

```
void SMassEntitiesList::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 565–589

```
567 Если (ColumnId != UE::MassDebugger::EntitiesList::Private::ColumnHandle)
569   Завершает вызов без значения
572 Если (SortPriority == EColumnSortPriority::Primary)
574   Записывает в bSortAscending значение InSortMode == EColumnSortMode::Ascending
577 Объявляет — auto SortHandle = [bAscending = bSortAscending](const TSharedPtr<FGridRow>& A, const TSharedPtr<FGridRow>& B) { const int32 Compare = B->Entity.Index - A->Entity.Index; return bAscending ? Compare > 0 : Compare <= 0; };
583 Вызывает GridRows.StableSort(SortHandle)
585 Если (TreeView.IsValid())
587   Вызывает TreeView->RequestListRefresh()
```

<a id="sym-1056825"></a>

## SMassEntitiesList::OnColumnSortModeChanged::__anon46b56ea30402

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 578 · function

```
SMassEntitiesList::OnColumnSortModeChanged::__anon46b56ea30402(const TSharedPtr<FGridRow>& A, const TSharedPtr<FGridRow>& B)
```

Лямбда AST · строки 578–581

```
577 Захват лямбды — [bAscending = bSortAscending]
579 Объявляет — const int32 Compare = B->Entity.Index - A->Entity.Index;
580 Возвращает bAscending ? Compare > 0 : Compare <= 0
```

<a id="sym-1056826"></a>

## SMassEntitiesList::TreeView_OnGetChildren

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 591 · function

```
void SMassEntitiesList::TreeView_OnGetChildren(SMassEntitiesList::EntitiesTableRowPtr InParent,TArray<SMassEntitiesList::EntitiesTableRowPtr> & OutChildren)
```

AST · строки 591–595

```
594 Завершает вызов без значения
```

<a id="sym-1056827"></a>

## SMassEntitiesList::TreeView_OnGenerateRow

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 597 · function

```
TSharedRef<ITableRow> SMassEntitiesList::TreeView_OnGenerateRow(SMassEntitiesList::EntitiesTableRowPtr Row,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 597–605

```
600 Объявляет — TSharedRef<ITableRow> TableRow = SNew(SMassEntitiesList::SEntitiesTableRow, OwnerTable) .EntitiesTableRow(Row);
604 Возвращает TableRow
```

<a id="sym-1056828"></a>

## SMassEntitiesList::SEntitiesTableRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 607 · function

```
void SMassEntitiesList::SEntitiesTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Границы Ctags · строки 607–672

```
609 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
610   Записывает в TableRowPtr значение InArgs._EntitiesTableRow
611   Объявляет — FGridRow& Row = *TableRowPtr;
613   Если (TableRowPtr.IsValid())
615     Объявляет — SMassEntitiesList& OwnerList = *Row.EntitiesList.Pin();
616     Если (OwnerList.DebuggerModel.IsValid() && !OwnerList.DebuggerModel->IsStale())
618       Объявляет — const FMassEntityManager& EntityManager = *(OwnerList.DebuggerModel->Environment->EntityManager.Pin());
619       Объявляет — FPropertyRowGeneratorArgs GeneratorArgs;
620       Записывает в GeneratorArgs.bShouldShowHiddenProperties значение true
621       Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
623       Записывает в Row.bDirty значение false
624       Объявляет — int32 FragmentDisplayCount = OwnerList.SelectedFragmentTypes.Num();
625       Вызывает Row.FragmentInfo.SetNum(FragmentDisplayCount)
627       Цикл — for (int i = 0; i < FragmentDisplayCount; i++)
629         Объявляет — const UScriptStruct* StructType = OwnerList.SelectedFragmentTypes[i];
630         Если (StructType && Row.FragmentInfo[i].StructType != StructType)
632           Записывает в Row.FragmentInfo[i].StructType значение StructType
633           Если (UE::Mass::IsA<FMassFragment>(StructType))
635             Записывает в Row.FragmentInfo[i].StructData значение FMassDebugger::GetFragmentData(EntityManager, OwnerList.SelectedFragmentTypes[i], Row.Entity)
636             Если (Row.FragmentInfo[i].StructData.IsValid())
638               Записывает в Row.FragmentInfo[i].PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(GeneratorArgs)
639               Вызывает Row.FragmentInfo[i].PropertyRowGenerator->SetStructure(Row.FragmentInfo[i].StructData)
642           Иначе
642             Если (UE::Mass::IsA<FMassSharedFragment>(StructType))
644               Записывает в Row.FragmentInfo[i].StructData значение FMassDebugger::GetSharedFragmentData(EntityManager, OwnerList.SelectedFragmentTypes[i], Row.Entity)
645               Если (Row.FragmentInfo[i].StructData.IsValid())
647                 Записывает в Row.FragmentInfo[i].PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(GeneratorArgs)
648                 Вызывает Row.FragmentInfo[i].PropertyRowGenerator->SetStructure(Row.FragmentInfo[i].StructData)
651             Иначе
651               Если (UE::Mass::IsA<FMassConstSharedFragment>(StructType))
653                 Записывает в Row.FragmentInfo[i].StructData значение FMassDebugger::GetConstSharedFragmentData(EntityManager, OwnerList.SelectedFragmentTypes[i], Row.Entity)
654                 Если (Row.FragmentInfo[i].StructData.IsValid())
656                   Записывает в Row.FragmentInfo[i].PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(GeneratorArgs)
657                   Вызывает Row.FragmentInfo[i].PropertyRowGenerator->SetStructure(Row.FragmentInfo[i].StructData)
660               Иначе
662                 Вызывает ensureMsgf(false, TEXT("Invalid entity data type(%s)"), *StructType->GetDisplayNameText().ToString())
669   Вызывает SetEnabled(true)
671 Вызывает Super::Construct(Super::FArguments(), InOwnerTableView)
```

<a id="sym-1056829"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 674 · function

```
TSharedRef<SWidget> SMassEntitiesList::SEntitiesTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

Границы Ctags · строки 674–732

```
676 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
677   Если (TableRowPtr && TableRowPtr->EntitiesList.IsValid())
679     Объявляет — SMassEntitiesList& OwnerList = *TableRowPtr->EntitiesList.Pin();
680     Если (!OwnerList.DebuggerModel->Environment.IsValid() || !OwnerList.DebuggerModel->Environment->GetEntityManager().IsValid())
683       Возвращает SNullWidget::NullWidget
686     Если (InColumnName == FName(TEXT("EntityHandle")))
688       Объявляет — FMassEntityHandle Entity = TableRowPtr->Entity;
689       Объявляет — TWeakPtr<const FMassEntityManager> WeakEntityManager = OwnerList.DebuggerModel->Environment->GetEntityManager().ToWeakPtr();
691       Возвращает SNew(SButton) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Text(FText::FromString(Entity.DebugGetDescription())) .OnClicked_Lambda([WeakEntityManager, Entity]() { if (Entity.IsValid() && WeakEntityManager.IsValid()) { FMassDebugger::SelectEntity(*WeakEntityManager.Pin(), Entity); } return FReply::Handled(); })
705     Объявляет — int32* ColumnIndex = OwnerList.ColumnIndexByID.Find(InColumnName);
707     Если (ColumnIndex && *ColumnIndex >= 0 && *ColumnIndex < OwnerList.Columns.Num())
709       Объявляет — FMassEntitiesListColumn& Column = OwnerList.Columns[*ColumnIndex];
711       Если (Column.StructType)
713         Перебор — for (SMassEntitiesList::FGridRow::FFragmentInfo& Info : TableRowPtr->FragmentInfo)
715           Если (Info.StructType == Column.StructType)
717             Если (Column.Property)
719               Возвращает GenerateDataWidget(Column.Property, Info)
721             Иначе
723               Возвращает GenerateBreakpointWidget(Info)
731 Возвращает SNullWidget::NullWidget
```

<a id="sym-1056830"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateWidgetForColumn::__anon46b56ea30502

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 696 · function

```
SMassEntitiesList::SEntitiesTableRow::GenerateWidgetForColumn::__anon46b56ea30502()
```

Лямбда AST · строки 696–702

```
695 Захват лямбды — [WeakEntityManager, Entity]
697 Если (Entity.IsValid() && WeakEntityManager.IsValid())
699   Вызывает FMassDebugger::SelectEntity(*WeakEntityManager.Pin(), Entity)
701 Возвращает FReply::Handled()
```

<a id="sym-1056831"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateBreakpointWidget

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 734 · function

```
TSharedRef<SWidget> SMassEntitiesList::SEntitiesTableRow::GenerateBreakpointWidget(SMassEntitiesList::FGridRow::FFragmentInfo & Info)
```

Границы Ctags · строки 734–781

```
736 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
737   Объявляет — FMassEntityHandle Entity = TableRowPtr->Entity;
738   Объявляет — SMassEntitiesList& OwnerList = *TableRowPtr->EntitiesList.Pin();
739   Объявляет — TWeakPtr<FMassDebuggerModel> WeakModel = OwnerList.DebuggerModel.ToWeakPtr();
740   Если (!OwnerList.DebuggerModel->Environment.IsValid() || !OwnerList.DebuggerModel->Environment->GetEntityManager().IsValid())
743     Возвращает SNullWidget::NullWidget
745   Объявляет — TWeakPtr<const FMassEntityManager> WeakEntityManager = OwnerList.DebuggerModel->Environment->GetEntityManager().ToWeakPtr();
747   Объявляет — const UScriptStruct* FragmentType = Info.StructType;
749   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .ContentPadding(4.0f) .ToolTipText(LOCTEXT("SetWriteBreakpoint", "Set Write Breakpoint")) .OnClicked_Lambda([Entity, FragmentType, WeakModel]() { TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin(); if (Model.IsValid() && !Model->IsStale()) { FMassDebugger::SetFragmentWriteBreakpoint(*Model->Environment->EntityManager.Pin(), FragmentType, Entity); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericStop")) .DesiredSizeOverride(FVector2D(16, 16)) ] ] ]
778   Ветка препроцессора — #else //WITH_MASSENTITY_DEBUG
779     Возвращает SNullWidget::NullWidget
```

<a id="sym-1056832"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateBreakpointWidget::__anon46b56ea30602

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 763 · function

```
SMassEntitiesList::SEntitiesTableRow::GenerateBreakpointWidget::__anon46b56ea30602()
```

Лямбда AST · строки 763–770

```
762 Захват лямбды — [Entity, FragmentType, WeakModel]
764 Объявляет — TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin();
765 Если (Model.IsValid() && !Model->IsStale())
767   Вызывает FMassDebugger::SetFragmentWriteBreakpoint(*Model->Environment->EntityManager.Pin(), FragmentType, Entity)
769 Возвращает FReply::Handled()
```

<a id="sym-1056833"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateDataWidget

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.cpp, строка 783 · function

```
TSharedRef<SWidget> SMassEntitiesList::SEntitiesTableRow::GenerateDataWidget(const FProperty * Property,SMassEntitiesList::FGridRow::FFragmentInfo & Info)
```

Границы Ctags · строки 783–820

```
785 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
786   Если (Info.PropertyRowGenerator.IsValid())
788     Объявляет — SMassEntitiesList& OwnerList = *TableRowPtr->EntitiesList.Pin();
790     Если (!Property)
792       Возвращает SNullWidget::NullWidget
795     Вызывает OwnerList.NodesToSearch.Reserve(100)
796     Записывает в OwnerList.NodesToSearch значение Info.PropertyRowGenerator->GetRootTreeNodes()
799     Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = FindPropertyHandle(Property, OwnerList.NodesToSearch);
800     Вызывает OwnerList.NodesToSearch.Reset()
801     Если (PropertyHandle.IsValid())
803       Объявляет — TSharedPtr<SHorizontalBox> HBox = SNew(SHorizontalBox);
805       Объявляет — TSharedPtr<SVerticalBox> VBox = SNew(SVerticalBox);
806       Операция — HBox->AddSlot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Top) .AutoWidth() [ VBox.ToSharedRef() ]
813       Вызывает OwnerList.AddPropertyRecursive(HBox, VBox, PropertyHandle)
815       Возвращает HBox.ToSharedRef()
819 Возвращает SNullWidget::NullWidget
```

<a id="sym-1056834"></a>

## SMassEntitiesList::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 24 · function

```
SMassEntitiesList::SLATE_BEGIN_ARGS(SMassEntitiesList)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1056835"></a>

## SMassEntitiesList::SLATE_ARGUMENT

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 25 · prototype

```
SMassEntitiesList::SLATE_ARGUMENT(TArray<FMassEntityHandle>,Entities)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1056836"></a>

## SMassEntitiesList::SetEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 29 · prototype

```
void SMassEntitiesList::SetEntities(const TArray<FMassEntityHandle> & InEntities)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056809)

<a id="sym-1056837"></a>

## SMassEntitiesList::RefreshEntityData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 30 · prototype

```
void SMassEntitiesList::RefreshEntityData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056820)

<a id="sym-1056838"></a>

## SMassEntitiesList::Tick

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 32 · prototype

```
void SMassEntitiesList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056821)

<a id="sym-1056839"></a>

## SMassEntitiesList::SEntitiesTableRow::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 71 · function

```
SMassEntitiesList::SEntitiesTableRow::SLATE_BEGIN_ARGS(SEntitiesTableRow)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1056840"></a>

## SMassEntitiesList::SEntitiesTableRow::SLATE_ARGUMENT

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 72 · prototype

```
SMassEntitiesList::SEntitiesTableRow::SLATE_ARGUMENT(EntitiesTableRowPtr,EntitiesTableRow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1056841"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 77 · prototype

```
TSharedRef<SWidget> SMassEntitiesList::SEntitiesTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056829)

<a id="sym-1056842"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateBreakpointWidget

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 81 · prototype

```
TSharedRef<SWidget> SMassEntitiesList::SEntitiesTableRow::GenerateBreakpointWidget(FGridRow::FFragmentInfo & Info)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 723](symbols-1057.md#sym-1056829)

<a id="sym-1056843"></a>

## SMassEntitiesList::SEntitiesTableRow::GenerateDataWidget

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 82 · prototype

```
TSharedRef<SWidget> SMassEntitiesList::SEntitiesTableRow::GenerateDataWidget(const FProperty * Property,FGridRow::FFragmentInfo & Info)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 719](symbols-1057.md#sym-1056829)

<a id="sym-1056844"></a>

## SMassEntitiesList::GetFragmentSelectBox

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 85 · function

```
TSharedPtr<SBox> SMassEntitiesList::GetFragmentSelectBox()
```

AST · строки 85–88

```
87 Возвращает FragmentSelectBox
```

<a id="sym-1056845"></a>

## SMassEntitiesList::AutoUpdateEntityData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 90 · function

```
void SMassEntitiesList::AutoUpdateEntityData(bool bEnable)
```

Выполняет присваивание bAutoUpdateEntityData из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в bAutoUpdateEntityData значение bEnable
```

<a id="sym-1056846"></a>

## SMassEntitiesList::BuildGrid

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 100 · prototype

```
void SMassEntitiesList::BuildGrid()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056807)

<a id="sym-1056847"></a>

## SMassEntitiesList::PopulateGridColumns

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 101 · prototype

```
void SMassEntitiesList::PopulateGridColumns()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056814)

<a id="sym-1056848"></a>

## SMassEntitiesList::RefreshFragmentData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 102 · prototype

```
void SMassEntitiesList::RefreshFragmentData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056813)

<a id="sym-1056849"></a>

## SMassEntitiesList::AddPropertyRecursive

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 104 · prototype

```
void SMassEntitiesList::AddPropertyRecursive(TSharedPtr<SHorizontalBox> HBox,TSharedPtr<SVerticalBox> VBox,TSharedPtr<IPropertyHandle> Prop,bool bShowName=false)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056808)

<a id="sym-1056850"></a>

## SMassEntitiesList::OnClearAllSelectedFragmentsClicked

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 108 · prototype

```
FReply SMassEntitiesList::OnClearAllSelectedFragmentsClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056815)

<a id="sym-1056851"></a>

## SMassEntitiesList::OnFragmentCheckStateChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 114 · prototype

```
void SMassEntitiesList::OnFragmentCheckStateChanged(ECheckBoxState NewState,FName FragmentName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056816)

<a id="sym-1056852"></a>

## SMassEntitiesList::GetFragmentCheckState

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 115 · prototype

```
ECheckBoxState SMassEntitiesList::GetFragmentCheckState(FName FragmentName) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056818)

<a id="sym-1056853"></a>

## SMassEntitiesList::CreateFragmentSelectDropdown

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 116 · prototype

```
void SMassEntitiesList::CreateFragmentSelectDropdown()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056819)

<a id="sym-1056854"></a>

## SMassEntitiesList::UpdateTreeColumns

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 118 · prototype

```
void SMassEntitiesList::UpdateTreeColumns()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056822)

<a id="sym-1056855"></a>

## SMassEntitiesList::GetColumnSortMode

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 119 · prototype

```
EColumnSortMode::Type SMassEntitiesList::GetColumnSortMode(FName ColumnId) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056823)

<a id="sym-1056856"></a>

## SMassEntitiesList::OnColumnSortModeChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 120 · prototype

```
void SMassEntitiesList::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056824)

<a id="sym-1056857"></a>

## SMassEntitiesList::TreeView_OnGetChildren

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 123 · prototype

```
void SMassEntitiesList::TreeView_OnGetChildren(SMassEntitiesList::EntitiesTableRowPtr InParent,TArray<SMassEntitiesList::EntitiesTableRowPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056826)

<a id="sym-1056858"></a>

## SMassEntitiesList::TreeView_OnGenerateRow

Source/Editor/MassEntityDebugger/Private/SMassEntitiesList.h, строка 124 · prototype

```
TSharedRef<ITableRow> SMassEntitiesList::TreeView_OnGenerateRow(EntitiesTableRowPtr RowPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1056859"></a>

## SMassEntitiesView::Construct

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 20 · function

```
void SMassEntitiesView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel,uint32 InEntitiesViewIndex)
```

AST · строки 20–104

```
22 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
23   Вызывает Initialize(InDebuggerModel)
25   Записывает в EntitiesList значение SNew(SMassEntitiesList, InDebuggerModel)
26   Записывает в ListLabel значение SNew(STextBlock)
28   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ListLabel.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ EntitiesList->GetFragmentSelectBox().ToSharedRef() ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Text(LOCTEXT("ShowAllEntities", "ShowAllEntities")) .OnClicked(FOnClicked::CreateSP(this, &SMassEntitiesView::ShowAllEntities)) ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Text(LOCTEXT("RefreshEntityList", "Refresh Entities")) .OnClicked(FOnClicked::CreateSP(this, &SMassEntitiesView::RefreshEntityList)) ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Text(LOCTEXT("RefreshEntityData", "Refresh Entity Data")) .OnClicked(FOnClicked::CreateSP(this, &SMassEntitiesView::RefreshEntityData)) ] + SHorizontalBox::Slot() .Padding(5) .AutoWidth() [ SAssignNew(AutoUpdateCheckbox, SCheckBox) .OnCheckStateChanged(this, &SMassEntitiesView::OnAutoUpdateChanged) [ SNew(STextBlock) .Text(LOCTEXT("AutoUpdateEntityData", "Auto Update Entity Data")) ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ EntitiesList.ToSharedRef() ] ]
95   Вызывает InDebuggerModel->RegisterEntitiesView(SharedThis(this), InEntitiesViewIndex)
97   Ветка препроцессора — #else
98     Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("MassEntityDebuggingNotEnabled", "Mass Entity Debugging Not Enabled for this configuration")) ]
```

<a id="sym-1056860"></a>

## SMassEntitiesView::OnAutoUpdateChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 106 · function

```
void SMassEntitiesView::OnAutoUpdateChanged(ECheckBoxState NewState)
```

AST · строки 106–112

```
108 Если (EntitiesList.IsValid())
110   Вызывает EntitiesList->AutoUpdateEntityData(NewState == ECheckBoxState::Checked)
```

<a id="sym-1056861"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 114 · function

```
void SMassEntitiesView::ShowEntities(FMassArchetypeHandle InArchetypeHandle)
```

AST · строки 114–121

```
116 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
117   Записывает в ArchetypeHandle значение InArchetypeHandle
118   Записывает в ShowEntitiesFrom значение EShowEntitiesFrom::Archetype
119   Вызывает RefreshEntityList()
```

<a id="sym-1056862"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 123 · function

```
void SMassEntitiesView::ShowEntities(const TArray<FMassEntityHandle> & InEntities)
```

AST · строки 123–133

```
125 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
126   Записывает в ArchetypeHandle значение FMassArchetypeHandle()
127   Записывает в ShowEntitiesFrom значение EShowEntitiesFrom::List
128   Если (EntitiesList.IsValid())
130     Вызывает EntitiesList->SetEntities(InEntities)
```

<a id="sym-1056863"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 135 · function

```
void SMassEntitiesView::ShowEntities(FMassEntityQuery & InQuery)
```

AST · строки 135–142

```
137 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
138   Записывает в Query значение InQuery
139   Записывает в ShowEntitiesFrom значение EShowEntitiesFrom::Query
140   Вызывает RefreshEntityList()
```

<a id="sym-1056864"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 144 · function

```
void SMassEntitiesView::ShowEntities(TConstArrayView<FMassEntityQuery * > InQueries)
```

AST · строки 144–151

```
146 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
147   Записывает в Queries значение InQueries
148   Записывает в ShowEntitiesFrom значение EShowEntitiesFrom::QueryList
149   Вызывает RefreshEntityList()
```

<a id="sym-1056865"></a>

## SMassEntitiesView::ShowAllEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 153 · function

```
FReply SMassEntitiesView::ShowAllEntities()
```

AST · строки 153–161

```
155 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
156   Записывает в ArchetypeHandle значение FMassArchetypeHandle()
157   Записывает в ShowEntitiesFrom значение EShowEntitiesFrom::All
158   Вызывает RefreshEntityList()
160 Возвращает FReply::Handled()
```

<a id="sym-1056866"></a>

## SMassEntitiesView::ClearEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 163 · function

```
void SMassEntitiesView::ClearEntities()
```

AST · строки 163–170

```
165 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
166   Вызывает TempEntityList.Reset()
167   Записывает в ShowEntitiesFrom значение EShowEntitiesFrom::List
168   Вызывает RefreshEntityList()
```

<a id="sym-1056867"></a>

## SMassEntitiesView::RefreshEntityList

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 172 · function

```
FReply SMassEntitiesView::RefreshEntityList()
```

AST · строки 172–232

```
174 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
175   Если (!DebuggerModel.IsValid() || !DebuggerModel->Environment.IsValid() || !DebuggerModel->Environment->EntityManager.IsValid() || DebuggerModel->IsStale())
180     Вызывает TempEntityList.Reset()
181     Если (EntitiesList.IsValid())
183       Вызывает EntitiesList->SetEntities(TempEntityList)
185     Возвращает FReply::Handled()
188   Объявляет — const FMassEntityManager& EntityManager = *DebuggerModel->Environment->EntityManager.Pin().Get();
190   Выбор ветви — switch (ShowEntitiesFrom)
192     Ветка EShowEntitiesFrom::All
194       Объявляет — TArray<FMassArchetypeHandle> Archetypes = FMassDebugger::GetAllArchetypes(EntityManager);
195       Вызывает TempEntityList.Reset()
196       Перебор — for (FMassArchetypeHandle& ArchHandle : Archetypes)
198         Вызывает TempEntityList.Append(FMassDebugger::GetEntitiesOfArchetype(ArchHandle))
200       Вызывает EntitiesList->SetEntities(TempEntityList)
201       Выходит из ближайшего цикла или switch — break;
203     Ветка EShowEntitiesFrom::Archetype
204       Вызывает TempEntityList.Reset()
205       Вызывает TempEntityList.Append(FMassDebugger::GetEntitiesOfArchetype(ArchetypeHandle))
206       Вызывает EntitiesList->SetEntities(TempEntityList)
207       Выходит из ближайшего цикла или switch — break;
208     Ветка EShowEntitiesFrom::Query
209       Вызывает TempEntityList.Reset()
210       Вызывает TempEntityList.Append(FMassDebugger::GetEntitiesMatchingQuery(EntityManager, Query))
211       Вызывает EntitiesList->SetEntities(TempEntityList)
212       Выходит из ближайшего цикла или switch — break;
213     Ветка EShowEntitiesFrom::QueryList
215       Вызывает TempEntityList.Reset()
216       Перебор — for (FMassEntityQuery* QueryInList : Queries)
218         Если (QueryInList)
220           Вызывает TempEntityList.Append(FMassDebugger::GetEntitiesMatchingQuery(EntityManager, *QueryInList))
223       Вызывает EntitiesList->SetEntities(TempEntityList)
224       Выходит из ближайшего цикла или switch — break;
226     Ветка EShowEntitiesFrom::List
227     Ветка default
228       Выходит из ближайшего цикла или switch — break;
231 Возвращает FReply::Handled()
```

<a id="sym-1056868"></a>

## SMassEntitiesView::RefreshEntityData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 234 · function

```
FReply SMassEntitiesView::RefreshEntityData()
```

AST · строки 234–243

```
236 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
237   Если (EntitiesList.IsValid())
239     Вызывает EntitiesList->RefreshEntityData()
242 Возвращает FReply::Handled()
```

<a id="sym-1056869"></a>

## SMassEntitiesView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.cpp, строка 245 · function

```
void SMassEntitiesView::OnRefresh()
```

AST · строки 245–250

```
247 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
248   Вызывает RefreshEntityList()
```

<a id="sym-1056870"></a>

## SMassEntitiesView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 16 · function

```
SMassEntitiesView::SLATE_BEGIN_ARGS(SMassEntitiesView)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1056871"></a>

## SMassEntitiesView::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 19 · prototype

```
SMassEntitiesView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056872"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 23 · prototype

```
void SMassEntitiesView::ShowEntities(FMassArchetypeHandle InArchetypeHandle)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056861)

<a id="sym-1056873"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 24 · prototype

```
void SMassEntitiesView::ShowEntities(const TArray<FMassEntityHandle> & InEntities)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056862)

<a id="sym-1056874"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 25 · prototype

```
void SMassEntitiesView::ShowEntities(FMassEntityQuery & InQuery)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056863)

<a id="sym-1056875"></a>

## SMassEntitiesView::ShowEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 26 · prototype

```
void SMassEntitiesView::ShowEntities(TConstArrayView<FMassEntityQuery * > InQueries)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056864)

<a id="sym-1056876"></a>

## SMassEntitiesView::ClearEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 27 · prototype

```
void SMassEntitiesView::ClearEntities()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056866)

<a id="sym-1056877"></a>

## SMassEntitiesView::ShowAllEntities

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 38 · prototype

```
FReply SMassEntitiesView::ShowAllEntities()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056865)

<a id="sym-1056878"></a>

## SMassEntitiesView::RefreshEntityList

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 39 · prototype

```
FReply SMassEntitiesView::RefreshEntityList()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056867)

<a id="sym-1056879"></a>

## SMassEntitiesView::RefreshEntityData

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 40 · prototype

```
FReply SMassEntitiesView::RefreshEntityData()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056868)

<a id="sym-1056880"></a>

## SMassEntitiesView::OnAutoUpdateChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 42 · prototype

```
void SMassEntitiesView::OnAutoUpdateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056860)

<a id="sym-1056881"></a>

## SMassEntitiesView::GetUpdateInterval

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 43 · prototype

```
float SMassEntitiesView::GetUpdateInterval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1056882"></a>

## SMassEntitiesView::OnUpdateIntervalChanged

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 44 · prototype

```
void SMassEntitiesView::OnUpdateIntervalChanged(float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1056883"></a>

## SMassEntitiesView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 46 · prototype

```
void SMassEntitiesView::OnRefresh()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056869)

<a id="sym-1056884"></a>

## SMassEntitiesView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 49 · function

```
void SMassEntitiesView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1056885"></a>

## SMassEntitiesView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassEntitiesView.h, строка 55 · function

```
void SMassEntitiesView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-1056886"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::Construct

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 32 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 32–74

```
34 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
35   Вызывает Initialize(InDebuggerModel)
36   Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow) + SHeaderRow::Column(Private::ColumnName) .DefaultLabel(LOCTEXT("FragmentColumnName", "Fragment Type")) .FillWidth(0.5f) .SortMode(this, &SFragmentsView::GetColumnSortMode, Private::ColumnName.Resolve()) .OnSort(this, &SFragmentsView::OnColumnSortModeChanged) + SHeaderRow::Column(Private::ColumnNumArchetypes) .DefaultLabel(LOCTEXT("FragmentColumnArchetypes", "Archetypes")) .FillWidth(0.25f) .SortMode(this, &SFragmentsView::GetColumnSortMode, Private::ColumnNumArchetypes.Resolve()) .OnSort(this, &SFragmentsView::OnColumnSortModeChanged) + SHeaderRow::Column(Private::ColumnNumEntities) .DefaultLabel(LOCTEXT("FragmentColumnEntities", "Entities")) .FillWidth(0.25f) .SortMode(this, &SFragmentsView::GetColumnSortMode, Private::ColumnNumEntities.Resolve()) .OnSort(this, &SFragmentsView::OnColumnSortModeChanged);
54   Вызывает SAssignNew(FragmentsList, SListView<FFragmentsTableRowPtr>) .ListItemsSource(&FragmentListItemsSource) .OnGenerateRow(this, &SFragmentsView::OnGenerateFragmentRow) .HeaderRow(HeaderRowWidget)
59   Операция — ChildSlot [ FragmentsList.ToSharedRef() ]
64   Вызывает RefreshFragmentList()
66   Ветка препроцессора — #else // WITH_MASSENTITY_DEBUG
67     Операция — ChildSlot [ SNew(STextBlock) .Text(LOCTEXT("MassEntityDebuggingNotEnabled", "Mass Entity Debugging Not Enabled for this configuration")) .Justification(ETextJustify::Center) ]
```

<a id="sym-1056887"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnGenerateFragmentRow

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 76 · function

```
TSharedRef<ITableRow> UE::MassDebugger::FragmentsView::SFragmentsView::OnGenerateFragmentRow(FFragmentsTableRowPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SFragmentsTableRow, OwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает SNew(SFragmentsTableRow, OwnerTable, InItem)
```

<a id="sym-1056888"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::GetColumnSortMode

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 81 · function

```
EColumnSortMode::Type UE::MassDebugger::FragmentsView::SFragmentsView::GetColumnSortMode(FName ColumnId) const
```

AST · строки 81–89

```
83 Если (SortByColumnId != ColumnId)
85   Возвращает EColumnSortMode::None
88 Возвращает bSortAscending ? EColumnSortMode::Ascending : EColumnSortMode::Descending
```

<a id="sym-1056889"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnColumnSortModeChanged

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 91 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 91–99

```
93 Если (SortPriority == EColumnSortPriority::Primary)
95   Записывает в SortByColumnId значение ColumnId
96   Записывает в bSortAscending значение InSortMode == EColumnSortMode::Ascending ? true : false
98 Вызывает RefreshFragmentList()
```

<a id="sym-1056890"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 101 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsView::OnRefresh()
```

AST · строки 101–106

```
103 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
104   Вызывает RefreshFragmentList()
```

<a id="sym-1056891"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 108 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList()
```

AST · строки 108–160

```
110 Вызывает FragmentListItemsSource.Reset()
111 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
112   Если (!DebuggerModel.IsValid())
114     Завершает вызов без значения
117   Вызывает FragmentListItemsSource.Reserve(DebuggerModel->CachedFragmentData.Num())
119   Перебор — for (TSharedPtr<FMassDebuggerFragmentData>& FragmentData : DebuggerModel->CachedFragmentData)
123     Если (FragmentData->Archetypes.Num() > 0)
125       Вызывает FragmentListItemsSource.Add(FragmentData)
129   Если (SortByColumnId == Private::ColumnName)
131     Объявляет — auto SortName = [bAscending = bSortAscending](const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B) { const int32 Compare = A->Name.CompareTo(B->Name); return bAscending ? Compare < 0 : Compare >= 0; };
136     Вызывает FragmentListItemsSource.StableSort(SortName)
138   Иначе
138     Если (SortByColumnId == Private::ColumnNumArchetypes)
140       Объявляет — auto SortArchetypes = [bAscending = bSortAscending](const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B) { return bAscending ? A->Archetypes.Num() < B->Archetypes.Num() : A->Archetypes.Num() > B->Archetypes.Num(); };
144       Вызывает FragmentListItemsSource.StableSort(SortArchetypes)
146     Иначе
146       Если (SortByColumnId == Private::ColumnNumEntities)
148         Объявляет — auto SortEntities = [bAscending = bSortAscending](const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B) { return bAscending ? A->NumEntities < B->NumEntities : A->NumEntities > B->NumEntities; };
152         Вызывает FragmentListItemsSource.StableSort(SortEntities)
155   Если (FragmentsList.IsValid())
157     Вызывает FragmentsList->RequestListRefresh()
```

<a id="sym-1056892"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList::__anon2784bba40102

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 132 · function

```
UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList::__anon2784bba40102(const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [bAscending = bSortAscending]
133 Объявляет — const int32 Compare = A->Name.CompareTo(B->Name);
134 Возвращает bAscending ? Compare < 0 : Compare >= 0
```

<a id="sym-1056893"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList::__anon2784bba40202

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 141 · function

```
UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList::__anon2784bba40202(const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [bAscending = bSortAscending]
142 Возвращает bAscending ? A->Archetypes.Num() < B->Archetypes.Num() : A->Archetypes.Num() > B->Archetypes.Num()
```

<a id="sym-1056894"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList::__anon2784bba40302

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 149 · function

```
UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList::__anon2784bba40302(const TSharedPtr<FMassDebuggerFragmentData>& A, const TSharedPtr<FMassDebuggerFragmentData>& B)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [bAscending = bSortAscending]
150 Возвращает bAscending ? A->NumEntities < B->NumEntities : A->NumEntities > B->NumEntities
```

<a id="sym-1056895"></a>

## UE::MassDebugger::FragmentsView::SFragmentsTableRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 165 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FFragmentsTableRowPtr InFragmentDataPtr)
```

AST · строки 165–177

```
167 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
169   Записывает в FragmentDataPtr значение InFragmentDataPtr
171   Вызывает SMultiColumnTableRow<FFragmentsTableRowPtr>::Construct( SMultiColumnTableRow<FFragmentsTableRowPtr>::FArguments() .ShowSelection(false) , InOwnerTableView)
```

<a id="sym-1056896"></a>

## UE::MassDebugger::FragmentsView::SFragmentsTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.cpp, строка 179 · function

```
TSharedRef<SWidget> UE::MassDebugger::FragmentsView::SFragmentsTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 179–218

```
181 Объявляет — TSharedRef<SWidget> CellWidget = SNullWidget::NullWidget;
183 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
185   Если (!FragmentDataPtr.IsValid())
187     Возвращает CellWidget
190   Если (InColumnName == Private::ColumnName)
192     Вызывает SAssignNew(CellWidget, STextBlock) .Text(FragmentDataPtr->Name) .ToolTipText(FragmentDataPtr->Fragment.IsValid() ? FText::FromString(FragmentDataPtr->Fragment.Pin()->GetPathName()) : LOCTEXT("InvalidFragmentPath", "Invalid Fragment Struct"))
196   Иначе
196     Если (InColumnName == Private::ColumnNumArchetypes)
198       Вызывает SAssignNew(CellWidget, STextBlock) .Text(FText::AsNumber(FragmentDataPtr->Archetypes.Num())) .Justification(ETextJustify::Right)
202     Иначе
202       Если (InColumnName == Private::ColumnNumEntities)
204         Вызывает SAssignNew(CellWidget, STextBlock) .Text(FText::AsNumber(FragmentDataPtr->NumEntities)) .Justification(ETextJustify::Right)
211 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.f, 0.f)) .VAlign(VAlign_Center) [ CellWidget ]
```

<a id="sym-1056897"></a>

## UE::MassDebugger::FragmentsView::SFragmentsTableRow::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 29 · function

```
UE::MassDebugger::FragmentsView::SFragmentsTableRow::SLATE_BEGIN_ARGS(SFragmentsTableRow)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1056898"></a>

## UE::MassDebugger::FragmentsView::SFragmentsTableRow::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 30 · prototype

```
UE::MassDebugger::FragmentsView::SFragmentsTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056899"></a>

## UE::MassDebugger::FragmentsView::SFragmentsTableRow::GenerateWidgetForColumn

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 33 · prototype

```
TSharedRef<SWidget> UE::MassDebugger::FragmentsView::SFragmentsTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056896)

<a id="sym-1056900"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 43 · function

```
UE::MassDebugger::FragmentsView::SFragmentsView::SLATE_BEGIN_ARGS(SFragmentsView)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-1056901"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 45 · prototype

```
UE::MassDebugger::FragmentsView::SFragmentsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056902"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 48 · prototype

```
void UE::MassDebugger::FragmentsView::SFragmentsView::OnRefresh()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056890)

<a id="sym-1056903"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 49 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

AST · строки 49–50

```
50 Пустое тело функции.
```

<a id="sym-1056904"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 51 · function

```
void UE::MassDebugger::FragmentsView::SFragmentsView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-1056905"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnGenerateFragmentRow

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 55 · prototype

```
TSharedRef<ITableRow> UE::MassDebugger::FragmentsView::SFragmentsView::OnGenerateFragmentRow(FFragmentsTableRowPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056887)

<a id="sym-1056906"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 56 · prototype

```
void UE::MassDebugger::FragmentsView::SFragmentsView::RefreshFragmentList()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056891)

<a id="sym-1056907"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::GetColumnSortMode

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 58 · prototype

```
EColumnSortMode::Type UE::MassDebugger::FragmentsView::SFragmentsView::GetColumnSortMode(FName ColumnId) const
```

[Разбор связанной реализации](symbols-1057.md#sym-1056888)

<a id="sym-1056908"></a>

## UE::MassDebugger::FragmentsView::SFragmentsView::OnColumnSortModeChanged

Source/Editor/MassEntityDebugger/Private/SMassFragmentsView.h, строка 59 · prototype

```
void UE::MassDebugger::FragmentsView::SFragmentsView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056889)

<a id="sym-1056909"></a>

## FMassDebuggerProcessingGraphNodeTreeItem::FMassDebuggerProcessingGraphNodeTreeItem

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 18 · function

```
FMassDebuggerProcessingGraphNodeTreeItem::FMassDebuggerProcessingGraphNodeTreeItem(const FMassDebuggerProcessingGraphNode & InNode)
```

AST · строки 18–22

```
19 Инициализирует — : Node(InNode)
20 Пустое тело функции.
```

<a id="sym-1056910"></a>

## SMassProcessingGraphTableRow::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 32 · function

```
SMassProcessingGraphTableRow::SLATE_BEGIN_ARGS(SMassProcessingGraphTableRow)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1056911"></a>

## SMassProcessingGraphTableRow::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 33 · function

```
SMassProcessingGraphTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 33–93

```
37 Записывает в Item значение InEntryItem
39 Вызывает STableRow<FMassDebuggerProcessingGraphNodeTreeItemPtr>::ConstructInternal(STableRow::FArguments() .Padding(5.0f) , InOwnerTableView.ToSharedRef())
43 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) .IndentAmount(32) .BaseIndentLevel(0) ] + SHorizontalBox::Slot() [ SNew(SBox) .Padding(4, 2) [ SNew(STextBlock) .Text(Item->Node.GetLabel()) .ColorAndOpacity_Lambda([this]() { const FLinearColor Foreground = FStyleColors::Foreground.GetSpecifiedColor(); switch (Item->Node.GraphNodeSelection) { case EMassDebuggerProcessingGraphNodeSelection::None: return Item->Node.ProcessorData->bIsActive ? FLinearColor::White : FLinearColor::Gray; case EMassDebuggerProcessingGraphNodeSelection::WaitFor: return FMath::Lerp(Foreground, FLinearColor::Green, 0.75f); case EMassDebuggerProcessingGraphNodeSelection::Block: return FMath::Lerp(Foreground, FLinearColor::Red, 0.75f); default: return FLinearColor::White; } }) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) ] ]
```

<a id="sym-1056912"></a>

## SMassProcessingGraphTableRow::SLATE_END_ARGS::__anon2221cf4c0102

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 66 · function

```
SMassProcessingGraphTableRow::SLATE_END_ARGS::__anon2221cf4c0102()
```

Лямбда AST · строки 66–82

```
65 Захват лямбды — [this]
67 Объявляет — const FLinearColor Foreground = FStyleColors::Foreground.GetSpecifiedColor();
69 Выбор ветви — switch (Item->Node.GraphNodeSelection)
71   Ветка EMassDebuggerProcessingGraphNodeSelection::None
72     Возвращает Item->Node.ProcessorData->bIsActive ? FLinearColor::White : FLinearColor::Gray
75   Ветка EMassDebuggerProcessingGraphNodeSelection::WaitFor
76     Возвращает FMath::Lerp(Foreground, FLinearColor::Green, 0.75f)
77   Ветка EMassDebuggerProcessingGraphNodeSelection::Block
78     Возвращает FMath::Lerp(Foreground, FLinearColor::Red, 0.75f)
79   Ветка default
80     Возвращает FLinearColor::White
```

<a id="sym-1056913"></a>

## SMassProcessingGraphView::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 101 · function

```
void SMassProcessingGraphView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 101–133

```
103 Вызывает Initialize(InDebuggerModel)
105 Записывает в OffsetPerLevel значение InArgs._OffsetPerLevel.Get()
107 Записывает в ItemsBox значение SNew(SVerticalBox)
109 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ SAssignNew(GraphNodesTree, STreeView<TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootNodes) .TreeViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("PropertyTable.InViewport.ListView")) .OnGenerateRow_Lambda([this](TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem> Item, const TSharedPtr<STableViewBase>& OwnerTable) { return SNew(SMassProcessingGraphTableRow, OwnerTable, Item); }) .OnGetChildren_Lambda([](TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem> InItem, TArray<TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>>& OutChildren) { if (InItem->ChildItems.Num()) { OutChildren.Append(InItem->ChildItems); } }) .OnSelectionChanged(this, &SMassProcessingGraphView::HandleSelectionChanged) ] ]
```

<a id="sym-1056914"></a>

## SMassProcessingGraphView::Construct::__anon2221cf4c0202

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 120 · function

```
SMassProcessingGraphView::Construct::__anon2221cf4c0202(TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem> Item, const TSharedPtr<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Возвращает SNew(SMassProcessingGraphTableRow, OwnerTable, Item)
```

<a id="sym-1056915"></a>

## SMassProcessingGraphView::Construct::__anon2221cf4c0302

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 124 · function

```
SMassProcessingGraphView::Construct::__anon2221cf4c0302(TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem> InItem, TArray<TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>>& OutChildren)
```

Лямбда AST · строки 124–129

```
123 Захват лямбды — []
125 Если (InItem->ChildItems.Num())
127   Вызывает OutChildren.Append(InItem->ChildItems)
```

<a id="sym-1056916"></a>

## SMassProcessingGraphView::Display

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 135 · function

```
void SMassProcessingGraphView::Display(TSharedPtr<FMassDebuggerProcessingGraph> InProcessingGraphData)
```

AST · строки 135–190

```
137 Вызывает ItemsBox->ClearChildren()
138 Вызывает RootNodes.Reset()
139 Вызывает AllNodes.Reset()
141 Если (!InProcessingGraphData || InProcessingGraphData->GraphNodes.Num() == 0)
143   Вызывает GraphNodesTree->RebuildList()
144   Завершает вызов без значения
147 Объявляет — const FSlateBrush* Brush = FMassDebuggerStyle::GetBrush("MassDebug.Fragment");
149 Объявляет — TArray<int32> Offset;
150 Вызывает Offset.Reserve(InProcessingGraphData->GraphNodes.Num())
151 Вызывает AllNodes.Reserve(InProcessingGraphData->GraphNodes.Num())
153 Перебор — for (const FMassDebuggerProcessingGraphNode& Node : InProcessingGraphData->GraphNodes)
155   Объявляет — const int32 ThisNodesIndex = AllNodes.Num();
156   Объявляет — TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>& SharedNode = AllNodes.Add_GetRef(MakeShareable(new FMassDebuggerProcessingGraphNodeTreeItem(Node)));
158   Объявляет — int32 MyOffset = INDEX_NONE;
159   Если (Node.WaitForNodes.Num())
161     Объявляет — int32 LastDependencyIndex = INDEX_NONE;
162     Перебор — for (const int32 DependencyIndex : Node.WaitForNodes)
164       Вызывает AllNodes[DependencyIndex]->Node.BlockNodes.Add(ThisNodesIndex)
167       Если (MyOffset <= Offset[DependencyIndex])
169         Записывает в MyOffset значение Offset[DependencyIndex]
170         Записывает в LastDependencyIndex значение DependencyIndex
173     Вызывает check(LastDependencyIndex != INDEX_NONE)
174     Вызывает AllNodes[LastDependencyIndex]->ChildItems.Add(SharedNode)
176   Иначе
178     Вызывает RootNodes.Add(SharedNode)
180   Операция — MyOffset++
181   Вызывает Offset.Add(MyOffset)
184 Вызывает GraphNodesTree->RebuildList()
186 Перебор — for (TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>& Node : AllNodes)
188   Вызывает GraphNodesTree->SetItemExpansion(Node, true)
```

<a id="sym-1056917"></a>

## SMassProcessingGraphView::HandleSelectionChanged

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 192 · function

```
void SMassProcessingGraphView::HandleSelectionChanged(TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem> InNode,ESelectInfo::Type InSelectInfo)
```

AST · строки 192–206

```
194 Если (InSelectInfo == ESelectInfo::Direct)
196   Завершает вызов без значения
199 Вызывает ClearSelection()
201 Если (InNode)
203   Вызывает DebuggerModel->SelectProcessor(InNode->Node.ProcessorData)
204   Вызывает MarkDependencies(InNode->Node)
```

<a id="sym-1056918"></a>

## SMassProcessingGraphView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 208 · function

```
void SMassProcessingGraphView::OnRefresh()
```

AST · строки 208–211

```
209 Пустое тело функции.
```

<a id="sym-1056919"></a>

## SMassProcessingGraphView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 213 · function

```
void SMassProcessingGraphView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type)
```

AST · строки 213–232

```
215 Вызывает ClearSelection()
216 Если (SelectedProcessors.Num() && SelectedProcessors[0].IsValid())
218   Объявляет — const uint32 ProcessorHash = SelectedProcessors[0]->ProcessorHash;
219   Объявляет — TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>* MatchingItem = AllNodes.FindByPredicate([ProcessorHash](const TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>& Element) -> bool { return Element.IsValid() && Element->Node.ProcessorData && Element->Node.ProcessorData->ProcessorHash == ProcessorHash; });
224   Если (MatchingItem)
226     Вызывает GraphNodesTree->SetSelection(*MatchingItem)
227     Вызывает GraphNodesTree->RequestScrollIntoView(*MatchingItem)
228     Вызывает MarkDependencies((*MatchingItem)->Node)
229     Вызывает GraphNodesTree->RebuildList()
```

<a id="sym-1056920"></a>

## SMassProcessingGraphView::OnProcessorsSelected::__anon2221cf4c0402

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 220 · function

```
bool SMassProcessingGraphView::OnProcessorsSelected::__anon2221cf4c0402(const TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>& Element)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [ProcessorHash]
221 Возвращает Element.IsValid() && Element->Node.ProcessorData && Element->Node.ProcessorData->ProcessorHash == ProcessorHash
```

<a id="sym-1056921"></a>

## SMassProcessingGraphView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 234 · function

```
void SMassProcessingGraphView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type)
```

AST · строки 234–240

```
236 Если (DebuggerModel)
238   Вызывает OnProcessorsSelected(DebuggerModel->SelectedProcessors, ESelectInfo::Direct)
```

<a id="sym-1056922"></a>

## SMassProcessingGraphView::ClearSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 242 · function

```
void SMassProcessingGraphView::ClearSelection()
```

AST · строки 242–250

```
244 Вызывает GraphNodesTree->ClearSelection()
246 Перебор — for (TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem>& Node : AllNodes)
248   Записывает в Node->Node.GraphNodeSelection значение EMassDebuggerProcessingGraphNodeSelection::None
```

<a id="sym-1056923"></a>

## SMassProcessingGraphView::MarkDependencies

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.cpp, строка 252 · function

```
void SMassProcessingGraphView::MarkDependencies(const FMassDebuggerProcessingGraphNode & Node)
```

AST · строки 252–262

```
254 Перебор — for (const int32 DependencyIndex : Node.WaitForNodes)
256   Записывает в AllNodes[DependencyIndex]->Node.GraphNodeSelection значение EMassDebuggerProcessingGraphNodeSelection::WaitFor
258 Перебор — for (const int32 DependencyIndex : Node.BlockNodes)
260   Записывает в AllNodes[DependencyIndex]->Node.GraphNodeSelection значение EMassDebuggerProcessingGraphNodeSelection::Block
```

<a id="sym-1056924"></a>

## FMassDebuggerProcessingGraphNodeTreeItem::FMassDebuggerProcessingGraphNodeTreeItem

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 14 · prototype

```
FMassDebuggerProcessingGraphNodeTreeItem::FMassDebuggerProcessingGraphNodeTreeItem(const FMassDebuggerProcessingGraphNode & InNode)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056909)

<a id="sym-1056925"></a>

## SMassProcessingGraphView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 23 · function

```
SMassProcessingGraphView::SLATE_BEGIN_ARGS(SMassProcessingGraphView)
```

AST · строки 23–25

```
24 Инициализирует — : _OffsetPerLevel(10.f)
25 Пустое тело функции.
```

<a id="sym-1056926"></a>

## SMassProcessingGraphView::SLATE_ATTRIBUTE

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 26 · prototype

```
SMassProcessingGraphView::SLATE_ATTRIBUTE(float,OffsetPerLevel)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1056927"></a>

## SMassProcessingGraphView::Display

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 31 · prototype

```
void SMassProcessingGraphView::Display(TSharedPtr<FMassDebuggerProcessingGraph> InProcessingGraphData)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056916)

<a id="sym-1056928"></a>

## SMassProcessingGraphView::HandleSelectionChanged

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 34 · prototype

```
void SMassProcessingGraphView::HandleSelectionChanged(TSharedPtr<FMassDebuggerProcessingGraphNodeTreeItem> InNode,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056917)

<a id="sym-1056929"></a>

## SMassProcessingGraphView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 36 · prototype

```
void SMassProcessingGraphView::OnRefresh()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056918)

<a id="sym-1056930"></a>

## SMassProcessingGraphView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 37 · prototype

```
void SMassProcessingGraphView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056919)

<a id="sym-1056931"></a>

## SMassProcessingGraphView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 38 · prototype

```
void SMassProcessingGraphView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056921)

<a id="sym-1056932"></a>

## SMassProcessingGraphView::ClearSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 40 · prototype

```
void SMassProcessingGraphView::ClearSelection()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056922)

<a id="sym-1056933"></a>

## SMassProcessingGraphView::MarkDependencies

Source/Editor/MassEntityDebugger/Private/SMassProcessingGraphView.h, строка 41 · prototype

```
void SMassProcessingGraphView::MarkDependencies(const FMassDebuggerProcessingGraphNode & Node)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056923)

<a id="sym-1056934"></a>

## SMassProcessingGraphListTableRow::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 18 · function

```
SMassProcessingGraphListTableRow::SLATE_BEGIN_ARGS(SMassProcessingGraphListTableRow)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1056935"></a>

## SMassProcessingGraphListTableRow::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 19 · function

```
SMassProcessingGraphListTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 19–32

```
23 Записывает в Item значение InEntryItem
25 Вызывает STableRow<FMassDebuggerProcessingGraphPtr>::Construct(STableRow<FMassDebuggerProcessingGraphPtr>::FArguments(), InOwnerTableView)
27 Операция — ChildSlot [ SNew(STextBlock) .Text(FText::FromString(Item->Label)) ]
```

<a id="sym-1056936"></a>

## SMassProcessingView::~SMassProcessingView

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 40 · function

```
SMassProcessingView::~SMassProcessingView()
```

Передаёт управление DebuggerModel->OnRefreshDelegate.Remove с аргументами OnRefreshHandle. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает DebuggerModel->OnRefreshDelegate.Remove(OnRefreshHandle)
```

<a id="sym-1056937"></a>

## SMassProcessingView::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 45 · function

```
void SMassProcessingView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 45–87

```
47 Записывает в DebuggerModel значение InDebuggerModel
49 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(.3f) .MinSize(250.0f) [ SAssignNew(GraphsListWidget, SListView<TSharedPtr<FMassDebuggerProcessingGraph>>) .ListItemsSource(&DebuggerModel->CachedProcessingGraphs) .SelectionMode(ESelectionMode::Single) .OnGenerateRow_Lambda([](TSharedPtr<FMassDebuggerProcessingGraph> Item, const TSharedPtr<STableViewBase>& OwnerTable) { return SNew(SMassProcessingGraphListTableRow, OwnerTable.ToSharedRef(), Item); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FMassDebuggerProcessingGraph> SelectedItem, ESelectInfo::Type SelectInfo) { if (SelectedItem) { SelectedLabel = SelectedItem->Label; } else { SelectedLabel.Empty(); } ProcessingGraphWidget->Display(SelectedItem); }) ] + SSplitter::Slot() .Value(.7f) [ SAssignNew(ProcessingGraphWidget, SMassProcessingGraphView, InDebuggerModel) ] ]
86 Записывает в OnRefreshHandle значение DebuggerModel->OnRefreshDelegate.AddRaw(this, &SMassProcessingView::OnRefresh)
```

<a id="sym-1056938"></a>

## SMassProcessingView::Construct::__anon67dd4e1a0102

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 62 · function

```
SMassProcessingView::Construct::__anon67dd4e1a0102(TSharedPtr<FMassDebuggerProcessingGraph> Item, const TSharedPtr<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Возвращает SNew(SMassProcessingGraphListTableRow, OwnerTable.ToSharedRef(), Item)
```

<a id="sym-1056939"></a>

## SMassProcessingView::Construct::__anon67dd4e1a0202

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 66 · function

```
SMassProcessingView::Construct::__anon67dd4e1a0202(TSharedPtr<FMassDebuggerProcessingGraph> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 66–76

```
65 Захват лямбды — [this]
67 Если (SelectedItem)
69   Записывает в SelectedLabel значение SelectedItem->Label
71 Иначе
73   Вызывает SelectedLabel.Empty()
75 Вызывает ProcessingGraphWidget->Display(SelectedItem)
```

<a id="sym-1056940"></a>

## SMassProcessingView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.cpp, строка 89 · function

```
void SMassProcessingView::OnRefresh()
```

AST · строки 89–110

```
91 Вызывает GraphsListWidget->RequestListRefresh()
92 Если (DebuggerModel.IsValid() && DebuggerModel->CachedProcessingGraphs.Num() > 0)
94   Объявляет — int SelectedIndex = 0;
96   Если (!SelectedLabel.IsEmpty())
98     Цикл — for (int i = 0; i < DebuggerModel->CachedProcessingGraphs.Num(); i++)
100       Если (DebuggerModel->CachedProcessingGraphs[i]->Label == SelectedLabel)
102         Записывает в SelectedIndex значение i
103         Выходит из ближайшего цикла или switch — break;
108   Вызывает GraphsListWidget->SetSelection(DebuggerModel->CachedProcessingGraphs[SelectedIndex])
```

<a id="sym-1056941"></a>

## SMassProcessingView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.h, строка 16 · function

```
SMassProcessingView::SLATE_BEGIN_ARGS(SMassProcessingView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1056942"></a>

## SMassProcessingView::~SMassProcessingView

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.h, строка 19 · prototype

```
SLATE_END_ARGS () SMassProcessingView::~SMassProcessingView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1056943"></a>

## SMassProcessingView::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.h, строка 21 · prototype

```
void SMassProcessingView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056937)

<a id="sym-1056944"></a>

## SMassProcessingView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassProcessingView.h, строка 24 · prototype

```
void SMassProcessingView::OnRefresh()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056940)

<a id="sym-1056945"></a>

## SMassProcessor::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessor.cpp, строка 18 · function

```
void SMassProcessor::Construct(const FArguments & InArgs,TSharedPtr<FMassDebuggerProcessorData> InProcessorData,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 18–82

```
20 Записывает в ProcessorData значение InProcessorData
21 Если (!ProcessorData)
23   Завершает вызов без значения
26 Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
28 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
29   Если (!ProcessorData->Description.IsEmpty())
31     Операция — Box->AddSlot() .AutoHeight() [ SNew(SBorder) .Padding(10.0f) [ SNew(STextBlock) .Text(FText::FromString(ProcessorData->Description)) ] ]
43   Если (ProcessorData->ProcessorRequirements->IsEmpty())
45     Операция — Box->AddSlot() .AutoHeight() [ SNew(SBorder) .Padding(10.0f) [ SNew(STextBlock) .Text(LOCTEXT("NoProcessorRequirements", "No Processor Requirements")) ] ]
56   Иначе
58     Операция — Box->AddSlot() .AutoHeight() [ SNew(SMassQuery, ProcessorData->ProcessorRequirements, InDebuggerModel) .EditName(FString::Format(TEXT("{0}:{1}"), { ProcessorData->Label, ProcessorData->ProcessorRequirements->Label.ToString() })) ]
66   Перебор — for (TSharedPtr<FMassDebuggerQueryData>& QueryData : ProcessorData->Queries)
68     Операция — Box->AddSlot() .AutoHeight() [ SNew(SMassQuery, QueryData, InDebuggerModel) .EditName(FString::Format(TEXT("{0}:{1}"), { ProcessorData->Label, QueryData->Label.ToString()})) ]
78 Операция — ChildSlot [ Box ]
```

<a id="sym-1056946"></a>

## SMassProcessor::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessor.h, строка 13 · function

```
SMassProcessor::SLATE_BEGIN_ARGS(SMassProcessor)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1056947"></a>

## SMassProcessor::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessor.h, строка 14 · prototype

```
SMassProcessor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056948"></a>

## SMassProcessorListTableRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 27 · function

```
void SMassProcessorListTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<FMassDebuggerProcessorData> & InEntryItem,TSharedRef<FMassDebuggerModel> DebuggerModel)
```

AST · строки 27–47

```
30 Если (!InEntryItem.IsValid())
32   Завершает вызов без значения
35 Записывает в Item значение InEntryItem
37 Вызывает Super::Construct(Super::FArguments(), InOwnerTableView)
39 Операция — ChildSlot [ SNew(SBox) .Padding(2.0f) [ SNew(SMassProcessorWidget, Item.ToSharedRef(), DebuggerModel) ] ]
```

<a id="sym-1056949"></a>

## SMassProcessorCollectionListView::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 65 · function

```
void SMassProcessorCollectionListView::Construct(const FArguments & InArgs,const TWeakPtr<SMassProcessorsView> & InWeakMainView)
```

AST · строки 65–69

```
67 Записывает в WeakMainView значение InWeakMainView
68 Вызывает Super::Construct(InArgs)
```

<a id="sym-1056950"></a>

## SMassProcessorCollectionListView::Private_ClearSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 71 · function

```
void SMassProcessorCollectionListView::Private_ClearSelection()
```

AST · строки 71–78

```
73 Если (TSharedPtr<SMassProcessorsView> SharedMainView = WeakMainView.Pin())
75   Вызывает SharedMainView->OnClearSelection(*this)
77 Вызывает SListView::Private_ClearSelection()
```

<a id="sym-1056951"></a>

## SMassProcessorCollectionTableRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 93 · function

```
void SMassProcessorCollectionTableRow::Construct(const FArguments &,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<FMassDebuggerModel::FProcessorCollection> & InEntryItem,const TSharedRef<SMassProcessorsView> & MainView,TSharedRef<FMassDebuggerModel> DebuggerModel)
```

AST · строки 93–128

```
96 Записывает в CollectionItem значение InEntryItem
98 Вызывает Super::Construct(Super::FArguments(), InOwnerTableView)
100 Объявляет — TSharedPtr<SMassProcessorCollectionListView>& ProcessorsListWidget = MainView->ProcessorsListWidgets.AddDefaulted_GetRef();
102 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(FText::FromName(CollectionItem->Label)) .TextStyle(FAppStyle::Get(), "LargeText") ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SAssignNew(ProcessorsListWidget, SMassProcessorCollectionListView, MainView) .ListItemsSource(&CollectionItem->Container) .SelectionMode(ESelectionMode::None) .OnSelectionChanged(MainView->OnProcessorSelectionChanged) .OnGenerateRow_Lambda([DebuggerModel](FItemType Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SMassProcessorListTableRow, OwnerTable, Item, DebuggerModel); }) ] ]
```

<a id="sym-1056952"></a>

## SMassProcessorCollectionTableRow::Construct::__anon0e091e300102

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 123 · function

```
SMassProcessorCollectionTableRow::Construct::__anon0e091e300102(FItemType Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [DebuggerModel]
124 Возвращает SNew(SMassProcessorListTableRow, OwnerTable, Item, DebuggerModel)
```

<a id="sym-1056953"></a>

## SMassProcessorsView::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 137 · function

```
void SMassProcessorsView::Construct(const FArguments & InArgs,const TSharedRef<FMassDebuggerModel> & InDebuggerModel)
```

AST · строки 137–170

```
139 Вызывает Initialize(InDebuggerModel)
142 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(.35f) .MinSize(260.0f) [ SNew(SScrollBox) .Orientation(Orient_Vertical) + SScrollBox::Slot() .VAlign(VAlign_Top) [ SAssignNew(ProcessorCollectionsListWidget, SListView<TSharedPtr<FMassDebuggerModel::FProcessorCollection>>) .ListItemsSource(&DebuggerModel->CachedProcessorCollections) .SelectionMode(ESelectionMode::None) .Orientation(Orient_Horizontal) .OnGenerateRow_Lambda([SharedThis = StaticCastSharedRef<SMassProcessorsView>(AsShared()), InDebuggerModel] (TSharedPtr<FMassDebuggerModel::FProcessorCollection> Item, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SMassProcessorCollectionTableRow, OwnerTable, Item, SharedThis, InDebuggerModel); }) ] ] ]
169 Вызывает PopulateProcessorList()
```

<a id="sym-1056954"></a>

## SMassProcessorsView::Construct::__anon0e091e300202

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 162 · function

```
SMassProcessorsView::Construct::__anon0e091e300202(TSharedPtr<FMassDebuggerModel::FProcessorCollection> Item, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 162–164

```
160 Захват лямбды — [SharedThis = StaticCastSharedRef<SMassProcessorsView>(AsShared()), InDebuggerModel]
163 Возвращает SNew(SMassProcessorCollectionTableRow, OwnerTable, Item, SharedThis, InDebuggerModel)
```

<a id="sym-1056955"></a>

## SMassProcessorsView::ProcessorListSelectionChanged

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 173 · function

```
void SMassProcessorsView::ProcessorListSelectionChanged(TSharedPtr<FMassDebuggerProcessorData> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 173–190

```
175 Если (SelectInfo == ESelectInfo::Direct)
177   Завершает вызов без значения
180 Вызывает check(DebuggerModel)
182 Объявляет — TArray<TSharedPtr<FMassDebuggerProcessorData>> CurrentlySelectedProcessors;
183 Перебор — for (const auto& Widget : ProcessorsListWidgets)
185   Объявляет — TArray<TSharedPtr<FMassDebuggerProcessorData>> LocalSelectedProcessors;
186   Вызывает Widget->GetSelectedItems(LocalSelectedProcessors)
187   Вызывает CurrentlySelectedProcessors.Append(MoveTemp(LocalSelectedProcessors))
189 Вызывает DebuggerModel->SelectProcessors(CurrentlySelectedProcessors, SelectInfo)
```

<a id="sym-1056956"></a>

## SMassProcessorsView::OnClearSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 192 · function

```
void SMassProcessorsView::OnClearSelection(const SMassProcessorCollectionListView & TransientSource)
```

AST · строки 192–208

```
194 Если (bClearingSelection)
196   Завершает вызов без значения
199 Объявляет — TGuardValue<bool> GuardValue(bClearingSelection, true);
201 Перебор — for (const auto& Widget : ProcessorsListWidgets)
203   Если (Widget.Get() != &TransientSource)
205     Вызывает Widget->ClearSelection()
```

<a id="sym-1056957"></a>

## SMassProcessorsView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 210 · function

```
void SMassProcessorsView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

AST · строки 210–240

```
212 Объявляет — using namespace UE::Mass::Debug::UI::Private;
213 Объявляет — using namespace UE::Mass::Debug;
215 Если (!DebuggerModel)
217   Завершает вызов без значения
220 Если (SelectInfo == ESelectInfo::Direct)
222   Перебор — for (const auto& Widget : ProcessorsListWidgets)
224     Вызывает Widget->ClearSelection()
228 Если (SelectedProcessors.Num())
230   Если (SelectInfo == ESelectInfo::Direct)
232     Перебор — for (const auto& Widget : ProcessorsListWidgets)
234       Вызывает Widget->SetItemSelection(SelectedProcessors, /*bSelected=*/true, ESelectInfo::OnMouseClick)
239 Вызывает ProcessorCollectionsListWidget->RequestListRefresh()
```

<a id="sym-1056958"></a>

## SMassProcessorsView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 242 · function

```
void SMassProcessorsView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

Передаёт управление OnProcessorsSelected с аргументами DebuggerModel->SelectedProcessors, ESelectInfo::Direct. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает OnProcessorsSelected(DebuggerModel->SelectedProcessors, ESelectInfo::Direct)
```

<a id="sym-1056959"></a>

## SMassProcessorsView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 247 · function

```
void SMassProcessorsView::OnRefresh()
```

Передаёт управление PopulateProcessorList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает PopulateProcessorList()
```

<a id="sym-1056960"></a>

## SMassProcessorsView::PopulateProcessorList

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.cpp, строка 252 · function

```
void SMassProcessorsView::PopulateProcessorList()
```

AST · строки 252–258

```
254 Вызывает check(DebuggerModel.IsValid())
255 Вызывает DebuggerModel->ClearProcessorSelection()
257 Вызывает ProcessorCollectionsListWidget->RequestListRefresh()
```

<a id="sym-1056961"></a>

## SMassProcessorsView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 20 · function

```
SMassProcessorsView::SLATE_BEGIN_ARGS(SMassProcessorsView)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1056962"></a>

## SMassProcessorsView::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 23 · prototype

```
SMassProcessorsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1056963"></a>

## SMassProcessorsView::PopulateProcessorList

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 27 · prototype

```
void SMassProcessorsView::PopulateProcessorList()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056960)

<a id="sym-1056964"></a>

## SMassProcessorsView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 30 · prototype

```
void SMassProcessorsView::OnRefresh()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056959)

<a id="sym-1056965"></a>

## SMassProcessorsView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 31 · prototype

```
void SMassProcessorsView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056957)

<a id="sym-1056966"></a>

## SMassProcessorsView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 32 · prototype

```
void SMassProcessorsView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056958)

<a id="sym-1056967"></a>

## SMassProcessorsView::ProcessorListSelectionChanged

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 34 · prototype

```
void SMassProcessorsView::ProcessorListSelectionChanged(TSharedPtr<FMassDebuggerProcessorData> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056955)

<a id="sym-1056968"></a>

## SMassProcessorsView::OnClearSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 38 · prototype

```
void SMassProcessorsView::OnClearSelection(const SMassProcessorCollectionListView & TransientSource)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056956)

<a id="sym-1056969"></a>

## SMassProcessorsView::DECLARE_DELEGATE_TwoParams

Source/Editor/MassEntityDebugger/Private/SMassProcessorsView.h, строка 45 · prototype

```
SMassProcessorsView::DECLARE_DELEGATE_TwoParams(FOnProcessorSelectionChanged,TSharedPtr<FMassDebuggerProcessorData>,ESelectInfo::Type)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnProcessorSelectionChanged,TSharedPtr<FMassDebuggerProcessorData>,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1056970"></a>

## SMassProcessorWidget::~SMassProcessorWidget

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 17 · function

```
SMassProcessorWidget::~SMassProcessorWidget()
```

AST · строки 17–23

```
19 Если (DebuggerModel.IsValid())
21   Вызывает DebuggerModel->OnFragmentSelectedDelegate.Remove(OnFragmentSelectChangeHandle)
```

<a id="sym-1056971"></a>

## SMassProcessorWidget::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 25 · function

```
void SMassProcessorWidget::Construct(const FArguments & InArgs,TSharedPtr<FMassDebuggerProcessorData> InDebuggerProcessorData,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 25–162

```
27 Записывает в ProcessorData значение InDebuggerProcessorData
28 Записывает в DebuggerModel значение InDebuggerModel
30 Записывает в OnFragmentSelectChangeHandle значение DebuggerModel->OnFragmentSelectedDelegate.AddSP(this, &SMassProcessorWidget::HandleFragmentSelected)
32 Записывает в bIsExpandedText значение false
33 Записывает в bIsExpandedGraph значение false
35 Если (!ProcessorData.IsValid())
37   Операция — ChildSlot [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "LargeText") .Text(LOCTEXT("InvalidDebugProcessorData", "Invalid Debug Processor Data")) ]
43   Завершает вызов без значения
46 Объявляет — FMassDebuggerProcessorData& ProcData = *ProcessorData.Get();
48 Операция — ChildSlot [ SAssignNew(Border, SBorder) .BorderImage(GetBorderByFragmentSelection()) .BorderBackgroundColor(FLinearColor::Gray) .Padding(1.0f) [ SNew(SBorder) .BorderImage(FMassDebuggerStyle::GetBrush("MassDebug.Processor.InnerBackground")) .Padding(2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .Content() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText") .Text(FText::FromString(ProcData.Label)) ] .OnClicked(FOnClicked::CreateSP(this, &SMassProcessorWidget::HandleSelectProcessorClicked)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("ShowFragmentAccess", "Show Fragment Access")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ] .OnClicked(FOnClicked::CreateSP(this, &SMassProcessorWidget::HandleExpandTextClicked)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("ShowStats", "Show Stats")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.LOD")) ] .OnClicked(FOnClicked::CreateSP(this, &SMassProcessorWidget::HandleExpandGraphClicked)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("OpenSourceLocation", "Open Source Location")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.C++")) ] .OnClicked(FOnClicked::CreateSP(this, &SMassProcessorWidget::HandleOpenSourceLocationClicked)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ToolTipText(LOCTEXT("ShowAffectedEntities", "Show Affected Entities")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Search")) ] .OnClicked(FOnClicked::CreateSP(this, &SMassProcessorWidget::HandleShowEntitiesClicked)) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(TextBoxContainer, SBox) .Visibility(bIsExpandedText ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(STextBlock) .Text(LOCTEXT("DetailedProcessorInformation", "Detailed information about the processor...")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(GraphBoxContainer, SBox) .Visibility(bIsExpandedGraph ? EVisibility::Visible : EVisibility::Collapsed) [ // This is a placeholder for the stats/perf graph widget SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.LOD")) ] ] ] ] ]
```

<a id="sym-1056972"></a>

## SMassProcessorWidget::HandleSelectProcessorClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 164 · function

```
FReply SMassProcessorWidget::HandleSelectProcessorClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FReply::Handled()
```

<a id="sym-1056973"></a>

## SMassProcessorWidget::HandleExpandTextClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 169 · function

```
FReply SMassProcessorWidget::HandleExpandTextClicked()
```

AST · строки 169–178

```
171 Записывает в bIsExpandedText значение !bIsExpandedText
172 Если (TextBoxContainer.IsValid() && DebuggerModel.IsValid())
174   Вызывает TextBoxContainer->SetContent(SNew(SMassProcessor, ProcessorData, DebuggerModel.ToSharedRef()))
175   Вызывает TextBoxContainer->SetVisibility(bIsExpandedText ? EVisibility::Visible : EVisibility::Collapsed)
177 Возвращает FReply::Handled()
```

<a id="sym-1056974"></a>

## SMassProcessorWidget::HandleExpandGraphClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 180 · function

```
FReply SMassProcessorWidget::HandleExpandGraphClicked()
```

AST · строки 180–188

```
182 Записывает в bIsExpandedGraph значение !bIsExpandedGraph
183 Если (GraphBoxContainer.IsValid())
185   Вызывает GraphBoxContainer->SetVisibility(bIsExpandedGraph ? EVisibility::Visible : EVisibility::Collapsed)
187 Возвращает FReply::Handled()
```

<a id="sym-1056975"></a>

## SMassProcessorWidget::HandleOpenSourceLocationClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 190 · function

```
FReply SMassProcessorWidget::HandleOpenSourceLocationClicked()
```

AST · строки 190–204

```
192 Если (!ProcessorData.IsValid())
194   Возвращает FReply::Handled()
197 Объявляет — const UMassProcessor* Proc = ProcessorData.Get()->Processor.Get();
198 Если (Proc)
200   Вызывает FSourceCodeNavigation::NavigateToClass(Proc->GetClass())
203 Возвращает FReply::Handled()
```

<a id="sym-1056976"></a>

## SMassProcessorWidget::HandleShowEntitiesClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 206 · function

```
FReply SMassProcessorWidget::HandleShowEntitiesClicked()
```

AST · строки 206–222

```
208 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
209   Если (!ProcessorData.IsValid() || !DebuggerModel.IsValid())
211     Возвращает FReply::Handled()
214   Объявляет — const UMassProcessor* Proc = ProcessorData.Get()->Processor.Get();
215   Если (Proc)
217     Объявляет — TConstArrayView<FMassEntityQuery*> Queries = FMassDebugger::GetProcessorQueries(*Proc);
218     Вызывает DebuggerModel->ShowEntitiesView(0, Queries)
221 Возвращает FReply::Handled()
```

<a id="sym-1056977"></a>

## SMassProcessorWidget::HandleFragmentSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 224 · function

```
void SMassProcessorWidget::HandleFragmentSelected(FName SelectedFragment)
```

AST · строки 224–227

```
226 Вызывает Border->SetBorderImage(GetBorderByFragmentSelection())
```

<a id="sym-1056978"></a>

## SMassProcessorWidget::GetBorderByFragmentSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 229 · function

```
const FSlateBrush * SMassProcessorWidget::GetBorderByFragmentSelection()
```

AST · строки 229–318

```
231 Операция — enum AccessLevel { None = 0, Require, Read, Write, Block, MAX }
241 Объявляет — const FSlateBrush* AccessColor[] = { FMassDebuggerStyle::GetBrush("MassDebug.Processor"), FMassDebuggerStyle::GetBrush("MassDebug.Processor.AccessRequired"), FMassDebuggerStyle::GetBrush("MassDebug.Processor.AccessRead"), FMassDebuggerStyle::GetBrush("MassDebug.Processor.AccessWrite"), FMassDebuggerStyle::GetBrush("MassDebug.Processor.AccessBlock") };
249 Операция — static_assert(UE_ARRAY_COUNT(AccessColor) == int32(AccessLevel::MAX), "Ensure AccessLevel enum is 1:1 with the brush array");
251 Объявляет — FName SelectedFragment;
253 Если (DebuggerModel.IsValid())
255   Записывает в SelectedFragment значение DebuggerModel->GetSelectedFragment()
258 Объявляет — auto HasSelectedBit = [&SelectedFragment](const auto& Bitset) -> bool { #if WITH_MASSENTITY_DEBUG for (int32 Index = 0; Index < Bitset.StructTypesBitArray.Num(); ++Index) { if (Bitset.StructTypesBitArray[Index]) { FName setName = Bitset.GetImplementation().GetStructTracker().DebugGetStructTypeName(Index); if (setName == SelectedFragment) { return true; } } } #endif return false; };
275 Объявляет — auto GetHighestAccessLevel = [&SelectedFragment, &HasSelectedBit](const auto& ExecutionAccess, AccessLevel Highest) -> AccessLevel { if (Highest < AccessLevel::Write && HasSelectedBit(ExecutionAccess.Write)) { return AccessLevel::Write; } if (Highest < AccessLevel::Read && HasSelectedBit(ExecutionAccess.Read)) { return AccessLevel::Read; } return Highest; };
287 Объявляет — AccessLevel HighestAccess = AccessLevel::None;
289 Если (!SelectedFragment.IsNone())
291   Перебор — for (TSharedPtr<FMassDebuggerQueryData>& Query : ProcessorData->Queries)
293     Объявляет — FMassExecutionRequirements& ExecutionReqs = Query->ExecutionRequirements;
294     Если (HighestAccess < AccessLevel::Block && HasSelectedBit(ExecutionReqs.RequiredNoneTags))
296       Записывает в HighestAccess значение AccessLevel::Block
298     Если (HighestAccess < AccessLevel::Require && (HasSelectedBit(ExecutionReqs.RequiredAnyTags) || HasSelectedBit(ExecutionReqs.RequiredAllTags)))
300       Записывает в HighestAccess значение AccessLevel::Require
302     Иначе
304       Записывает в HighestAccess значение GetHighestAccessLevel(ExecutionReqs.Fragments, HighestAccess)
305       Записывает в HighestAccess значение GetHighestAccessLevel(ExecutionReqs.ChunkFragments, HighestAccess)
306       Записывает в HighestAccess значение GetHighestAccessLevel(ExecutionReqs.SharedFragments, HighestAccess)
307       Записывает в HighestAccess значение GetHighestAccessLevel(ExecutionReqs.RequiredSubsystems, HighestAccess)
309       Если (HighestAccess < AccessLevel::Read && HasSelectedBit(ExecutionReqs.ConstSharedFragments.Read))
311         Записывает в HighestAccess значение AccessLevel::Read
317 Возвращает AccessColor[HighestAccess]
```

<a id="sym-1056979"></a>

## SMassProcessorWidget::GetBorderByFragmentSelection::__anon7e495c190102

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 258 · function

```
bool SMassProcessorWidget::GetBorderByFragmentSelection::__anon7e495c190102(const auto& Bitset)
```

Лямбда AST · строки 258–273

```
258 Захват лямбды — [&SelectedFragment]
259 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
260   Цикл — for (int32 Index = 0; Index < Bitset.StructTypesBitArray.Num(); ++Index)
262     Если (Bitset.StructTypesBitArray[Index])
264       Объявляет — FName setName = Bitset.GetImplementation().GetStructTracker().DebugGetStructTypeName(Index);
265       Если (setName == SelectedFragment)
267         Возвращает true
272 Возвращает false
```

<a id="sym-1056980"></a>

## SMassProcessorWidget::GetBorderByFragmentSelection::__anon7e495c190202

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.cpp, строка 275 · function

```
AccessLevel SMassProcessorWidget::GetBorderByFragmentSelection::__anon7e495c190202(const auto& ExecutionAccess, AccessLevel Highest)
```

Лямбда AST · строки 275–285

```
275 Захват лямбды — [&SelectedFragment, &HasSelectedBit]
276 Если (Highest < AccessLevel::Write && HasSelectedBit(ExecutionAccess.Write))
278   Возвращает AccessLevel::Write
280 Если (Highest < AccessLevel::Read && HasSelectedBit(ExecutionAccess.Read))
282   Возвращает AccessLevel::Read
284 Возвращает Highest
```

<a id="sym-1056981"></a>

## SMassProcessorWidget::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 16 · function

```
SMassProcessorWidget::SLATE_BEGIN_ARGS(SMassProcessorWidget)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1056982"></a>

## SMassProcessorWidget::~SMassProcessorWidget

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 18 · prototype

```
SLATE_END_ARGS () SMassProcessorWidget::~SMassProcessorWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-1056983"></a>

## SMassProcessorWidget::Construct

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 20 · prototype

```
void SMassProcessorWidget::Construct(const FArguments & InArgs,TSharedPtr<FMassDebuggerProcessorData> InDebuggerProcessorData,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056971)

<a id="sym-1056984"></a>

## SMassProcessorWidget::HandleExpandTextClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 23 · prototype

```
FReply SMassProcessorWidget::HandleExpandTextClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056973)

<a id="sym-1056985"></a>

## SMassProcessorWidget::HandleExpandGraphClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 24 · prototype

```
FReply SMassProcessorWidget::HandleExpandGraphClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056974)

<a id="sym-1056986"></a>

## SMassProcessorWidget::HandleSelectProcessorClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 25 · prototype

```
FReply SMassProcessorWidget::HandleSelectProcessorClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056972)

<a id="sym-1056987"></a>

## SMassProcessorWidget::HandleOpenSourceLocationClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 26 · prototype

```
FReply SMassProcessorWidget::HandleOpenSourceLocationClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056975)

<a id="sym-1056988"></a>

## SMassProcessorWidget::HandleShowEntitiesClicked

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 27 · prototype

```
FReply SMassProcessorWidget::HandleShowEntitiesClicked()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056976)

<a id="sym-1056989"></a>

## SMassProcessorWidget::HandleFragmentSelected

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 28 · prototype

```
void SMassProcessorWidget::HandleFragmentSelected(FName SelectedFragment)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056977)

<a id="sym-1056990"></a>

## SMassProcessorWidget::GetBorderByFragmentSelection

Source/Editor/MassEntityDebugger/Private/SMassProcessorsWidget.h, строка 36 · prototype

```
const FSlateBrush * SMassProcessorWidget::GetBorderByFragmentSelection()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056978)

<a id="sym-1056991"></a>

## UE::Mass::Debugger::UI::Private::AddBitSetPair

Source/Editor/MassEntityDebugger/Private/SMassQuery.cpp, строка 19 · function

```
void UE::Mass::Debugger::UI::Private::AddBitSetPair(TSharedRef<SVerticalBox> & Box,const TMassExecutionAccess<TBitSet> & BitSetAccess,const FString & Label,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 19–35

```
21 Если (BitSetAccess.IsEmpty() == false)
23   Объявляет — static const FSlateBrush* RequiredAccessBrushes[] = { FMassDebuggerStyle::GetBrush("MassDebug.Fragment.ReadOnly") , FMassDebuggerStyle::GetBrush("MassDebug.Fragment.ReadWrite") };
28   Операция — Box->AddSlot() .AutoHeight() [ SNew(SMassBitSet<TBitSet>, InDebuggerModel, Label, BitSetAccess.AsArrayView(), RequiredAccessBrushes) .SlotPadding(5.0f) ]
```

<a id="sym-1056992"></a>

## SMassQuery::Construct

Source/Editor/MassEntityDebugger/Private/SMassQuery.cpp, строка 39 · function

```
void SMassQuery::Construct(const FArguments & InArgs,TSharedPtr<FMassDebuggerQueryData> InQueryData,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 39–119

```
41 Объявляет — using UE::Mass::Debugger::UI::Private::AddBitSetPair;
42 Объявляет — using UE::Mass::Debugger::UI::AddBitSet;
44 Объявляет — const FSlateColor ReadOnlyColor = FLinearColor(0.4f, 0.4f, 0.4f, 0.9f);
45 Объявляет — const FSlateColor ReadWriteColor = FLinearColor(0.1f, 0.8f, 0.1f, 0.9f);
47 Записывает в QueryData значение InQueryData
49 Объявляет — FMassExecutionRequirements& ExecutionRequirements = InQueryData->ExecutionRequirements;
50 Объявляет — TWeakPtr<FMassDebuggerModel> WeakDebuggerModel = InDebuggerModel;
51 Объявляет — FString EditName = InArgs._EditName.IsSet() ? InArgs._EditName.Get() : InQueryData->Label.ToString();
53 Объявляет — TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
54 Объявляет — static const FSlateBrush* ReadOnlyBrush = FMassDebuggerStyle::GetBrush("MassDebug.Fragment.ReadOnly");
56 Операция — Box->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(InQueryData->Label) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(FAppStyle::Get(), "LargeText") ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("OpenInQueryEditor", "Open In Query Editor")) .OnClicked_Lambda([WeakDebuggerModel, QueryDataPtr = InQueryData, EditName]() { if(TSharedPtr<FMassDebuggerModel> SharedModel = WeakDebuggerModel.Pin()) { SharedModel->ShowQueryInEditor(QueryDataPtr->SourceQuery, EditName); } return FReply::Handled(); }) ] ]
92 Вызывает AddBitSetPair(Box, ExecutionRequirements.Fragments, TEXT("Fragments"), InDebuggerModel)
93 Вызывает AddBitSet(Box, ExecutionRequirements.RequiredAllTags, TEXT("RequiredAllTags"), ReadOnlyBrush, InDebuggerModel)
94 Вызывает AddBitSet(Box, ExecutionRequirements.RequiredAnyTags, TEXT("RequiredAnyTags"), ReadOnlyBrush, InDebuggerModel)
95 Вызывает AddBitSet(Box, ExecutionRequirements.RequiredNoneTags,TEXT("RequiredNoneTags"), ReadOnlyBrush, InDebuggerModel)
96 Вызывает AddBitSetPair(Box, ExecutionRequirements.ChunkFragments, TEXT("Chunk Fragments"), InDebuggerModel)
97 Вызывает AddBitSetPair(Box, ExecutionRequirements.SharedFragments, TEXT("Shared Fragments"), InDebuggerModel)
98 Вызывает AddBitSetPair(Box, ExecutionRequirements.ConstSharedFragments, TEXT("Const Shared Fragments"), InDebuggerModel)
99 Вызывает AddBitSetPair(Box, ExecutionRequirements.RequiredSubsystems, TEXT("Required Subsystems"), InDebuggerModel)
101 Если (InQueryData->AdditionalInformation.IsEmpty() == false)
103   Операция — Box->AddSlot() .AutoHeight() [ SNew(SRichTextBlock) .Text(InQueryData->AdditionalInformation) ]
111 Операция — ChildSlot [ SNew(SBorder) .Padding(10.0f) [ Box ] ]
```

<a id="sym-1056993"></a>

## SMassQuery::Construct::__anonc63955780102

Source/Editor/MassEntityDebugger/Private/SMassQuery.cpp, строка 82 · function

```
SMassQuery::Construct::__anonc63955780102()
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [WeakDebuggerModel, QueryDataPtr = InQueryData, EditName]
83 Если (TSharedPtr<FMassDebuggerModel> SharedModel = WeakDebuggerModel.Pin())
85   Вызывает SharedModel->ShowQueryInEditor(QueryDataPtr->SourceQuery, EditName)
87 Возвращает FReply::Handled()
```

<a id="sym-1056994"></a>

## SMassQuery::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassQuery.h, строка 13 · function

```
SMassQuery::SLATE_BEGIN_ARGS(SMassQuery)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1056995"></a>

## SMassQuery::SLATE_ATTRIBUTE

Source/Editor/MassEntityDebugger/Private/SMassQuery.h, строка 14 · prototype

```
SMassQuery::SLATE_ATTRIBUTE(FString,EditName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1056996"></a>

## UE::MassDebugger::SQueryEditor::Construct

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 19 · function

```
void UE::MassDebugger::SQueryEditor::Construct(const FArguments & InArgs)
```

AST · строки 19–149

```
21 Записывает в DebuggerModel значение InArgs._DebuggerModel
22 Записывает в OnRequirementsChanged значение InArgs._OnRequirementsChanged
24 Объявляет — TWeakPtr<SQueryEditor> WeakThisPtr = StaticCastWeakPtr<SQueryEditor>(AsWeak());
26 Если (TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin())
28   Вызывает Model->CacheFragmentData()
29   Вызывает Model->CacheTagData()
31   Перебор — for (const TSharedPtr<FMassDebuggerFragmentData>& FragData : Model->CachedFragmentData)
33     Если (FragData->Fragment.IsValid())
35       Объявляет — int32 Index = AvailableFragmentNames.Add(MakeShared<FString>(FragData->Fragment->GetName()));
36       Вызывает FragmentNamesToTypes.Add(*AvailableFragmentNames[Index], FragData->Fragment)
39   Перебор — for (const TSharedPtr<FMassDebuggerFragmentData>& TagData : Model->CachedTagData)
41     Если (TagData->Fragment.IsValid())
43       Объявляет — int32 Index = AvailableTagNames.Add(MakeShared<FString>(TagData->Fragment->GetName()));
44       Вызывает TagNamesToTypes.Add(*AvailableTagNames[Index], TagData->Fragment)
49 Объявляет — const UEnum* FragmentAccessEnum = StaticEnum<EMassFragmentAccess>();
50 Цикл — for (int32 i = 0; i < FragmentAccessEnum->NumEnums() - 1; ++i)
52   Объявляет — int64 AccessValue = FragmentAccessEnum->GetValueByIndex(i);
53   Если (AccessValue != INDEX_NONE)
55     Вызывает FragmentAccessNames.Add(MakeShared<FName>(FragmentAccessEnum->GetNameByIndex(i)))
56     Вызывает FragmentAccessMap.Add(FragmentAccessEnum->GetNameByIndex(i), static_cast<EMassFragmentAccess>(AccessValue))
60 Объявляет — const UEnum* FragmentPresenceEnum = StaticEnum<EMassFragmentPresence>();
61 Цикл — for (int32 i = 0; i < FragmentPresenceEnum->NumEnums() - 1; ++i)
63   Объявляет — int64 PresenceValue = FragmentPresenceEnum->GetValueByIndex(i);
64   Если (PresenceValue != INDEX_NONE)
66     Вызывает FragmentPresenceNames.Add(MakeShared<FName>(FragmentPresenceEnum->GetNameByIndex(i)))
67     Вызывает FragmentPresenceMap.Add(FragmentPresenceEnum->GetNameByIndex(i), static_cast<EMassFragmentPresence>(PresenceValue))
71 Вызывает Load()
73 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SEditableTextBox) .Text_Lambda([WeakThisPtr]() { if (TSharedPtr<SQueryEditor> SharedThis = WeakThisPtr.Pin()) { return SharedThis->Query.IsValid() ? FText::FromString(SharedThis->Query->Name) : FText::GetEmpty(); } return FText::GetEmpty(); }) .OnTextCommitted(this, &SQueryEditor::HandleNameTextCommitted) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FragmentsLabel", "Fragment Requirements")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .Text(LOCTEXT("AddFragBtn", "Add Fragment")) .OnClicked(this, &SQueryEditor::OnAddFragment) ] ] + SVerticalBox::Slot() .FillHeight(0.5f) .Padding(2.0f) [ SAssignNew(FragmentListView, SListView<TSharedPtr<FFragmentEntry>>) .ListItemsSource(&FragmentEntries) .OnGenerateRow(this, &SQueryEditor::OnGenerateFragmentRow) ] + SVerticalBox::Slot() .AutoHeight() .Padding(.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("TagsLabel", "Tag Requirements")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SButton) .Text(LOCTEXT("AddTagBtn", "Add Tag")) .OnClicked(this, &SQueryEditor::OnAddTag) ] ] + SVerticalBox::Slot() .FillHeight(0.5f) .Padding(2.0f) [ SAssignNew(TagListView, SListView<TSharedPtr<FFragmentEntry>>) .ListItemsSource(&TagEntries) .OnGenerateRow(this, &SQueryEditor::OnGenerateTagRow) ] ]
```

<a id="sym-1056997"></a>

## UE::MassDebugger::SQueryEditor::Construct::__anon93139fff0102

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 82 · function

```
UE::MassDebugger::SQueryEditor::Construct::__anon93139fff0102()
```

Лямбда AST · строки 82–91

```
81 Захват лямбды — [WeakThisPtr]
83 Если (TSharedPtr<SQueryEditor> SharedThis = WeakThisPtr.Pin())
85   Возвращает SharedThis->Query.IsValid() ? FText::FromString(SharedThis->Query->Name) : FText::GetEmpty()
90 Возвращает FText::GetEmpty()
```

<a id="sym-1056998"></a>

## UE::MassDebugger::SQueryEditor::SetQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 151 · function

```
void UE::MassDebugger::SQueryEditor::SetQuery(TSharedPtr<FEditableQuery> & InQuery)
```

AST · строки 151–155

```
153 Записывает в Query значение InQuery
154 Вызывает Load()
```

<a id="sym-1056999"></a>

## UE::MassDebugger::SQueryEditor::ApplyChanges

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 157 · function

```
void UE::MassDebugger::SQueryEditor::ApplyChanges()
```

AST · строки 157–168

```
159 Если (Query.IsValid())
161   Записывает в Query->FragmentRequirements значение FragmentEntries
162   Записывает в Query->TagRequirements значение TagEntries
164 Иначе
166   Вызывает Load()
```

<a id="sym-1057000"></a>

## UE::MassDebugger::SQueryEditor::Load

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 170 · function

```
void UE::MassDebugger::SQueryEditor::Load()
```

AST · строки 170–191

```
172 Если (Query.IsValid())
174   Записывает в FragmentEntries значение Query->FragmentRequirements
175   Записывает в TagEntries значение Query->TagRequirements
177 Иначе
179   Вызывает FragmentEntries.Reset()
180   Вызывает TagEntries.Empty()
183 Если (FragmentListView.IsValid())
185   Вызывает FragmentListView->RequestListRefresh()
187 Если (TagListView.IsValid())
189   Вызывает TagListView->RequestListRefresh()
```

