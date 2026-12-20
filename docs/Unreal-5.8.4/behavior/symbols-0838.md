# Записи 837001–838000

[По модулям](README.md) · [Предыдущий том](symbols-0837.md) · [Следующий том](symbols-0839.md)

<a id="sym-837001"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1822 · function

```
FAvaRundownSubList & UAvaRundown::GetSubList(int32 InSubListIndex)
```

Границы Ctags · строки 1822–1825

```
1824 Возвращает SubLists.IsValidIndex(InSubListIndex) ? SubLists[InSubListIndex] : InvalidSubListMutable
```

<a id="sym-837002"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1827 · function

```
const FAvaRundownSubList & UAvaRundown::GetSubList(const FGuid & InSubListId) const
```

Границы Ctags · строки 1827–1831

```
1829 Объявляет — const int32 *Index = SubListIndices.Find(InSubListId);
1830 Возвращает Index ? GetSubList(*Index) : InvalidSubList
```

<a id="sym-837003"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1833 · function

```
FAvaRundownSubList & UAvaRundown::GetSubList(const FGuid & InSubListId)
```

Границы Ctags · строки 1833–1837

```
1835 Объявляет — const int32 *Index = SubListIndices.Find(InSubListId);
1836 Возвращает Index ? GetSubList(*Index) : InvalidSubListMutable
```

<a id="sym-837004"></a>

## UAvaRundown::GetSubListIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1839 · function

```
int32 UAvaRundown::GetSubListIndex(const FAvaRundownSubList & InSubList) const
```

AST · строки 1839–1843

```
1841 Объявляет — const int32 *Index = SubListIndices.Find(InSubList.Id);
1842 Возвращает Index ? *Index : INDEX_NONE
```

<a id="sym-837005"></a>

## UAvaRundown::IsValidSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1845 · function

```
bool UAvaRundown::IsValidSubList(const FAvaRundownPageListReference & InPageListReference) const
```

AST · строки 1845–1848

```
1847 Возвращает InPageListReference.Type == EAvaRundownPageListType::View && SubListIndices.Contains(InPageListReference.SubListId)
```

<a id="sym-837006"></a>

## UAvaRundown::AddPageToSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1850 · function

```
bool UAvaRundown::AddPageToSubList(const FAvaRundownPageListReference & InPageListReference,int32 InPageId,const FAvaRundownPageInsertPosition & InInsertPosition)
```

AST · строки 1850–1887

```
1852 Если (!IsValidSubList(InPageListReference))
1854   Возвращает false
1857 Объявляет — FAvaRundownSubList& SubList = GetSubList(InPageListReference);
1859 Если (InstancedPages.PageIndices.Contains(InPageId) && !SubList.PageIds.Contains(InPageId))
1861   Объявляет — int32 ExistingPageIndex = INDEX_NONE;
1863   Если (InInsertPosition.IsValid())
1865     Записывает в ExistingPageIndex значение SubList.PageIds.IndexOfByKey(InInsertPosition.AdjacentId)
1868   Если (InInsertPosition.IsAddBelow() && SubList.PageIds.IsValidIndex(ExistingPageIndex))
1870     Операция — ++ExistingPageIndex
1873   Если (SubList.PageIds.IsValidIndex(ExistingPageIndex))
1875     Вызывает SubList.PageIds.Insert(InPageId, ExistingPageIndex)
1877   Иначе
1879     Вызывает SubList.PageIds.Add(InPageId)
1882   Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::AddedPages, {InPageId}})
1883   Возвращает true
1886 Возвращает false
```

<a id="sym-837007"></a>

## UAvaRundown::AddPagesToSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1889 · function

```
bool UAvaRundown::AddPagesToSubList(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPages)
```

AST · строки 1889–1915

```
1891 Если (IsValidSubList(InPageListReference))
1893   Объявляет — FAvaRundownSubList& SubList = GetSubList(InPageListReference);
1895   Объявляет — bool bAddedPage = false;
1898   Перебор — for (int32 PageId : InPages)
1900     Если (InstancedPages.PageIndices.Contains(PageId) && !SubList.PageIds.Contains(PageId))
1902       Вызывает SubList.PageIds.Add(PageId)
1903       Записывает в bAddedPage значение true
1907   Если (bAddedPage)
1909     Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::AddedPages, InPages})
1910     Возвращает true
1914 Возвращает false
```

<a id="sym-837008"></a>

## UAvaRundown::RemovePagesFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1917 · function

```
int32 UAvaRundown::RemovePagesFromSubList(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPages)
```

AST · строки 1917–1935

```
1919 Если (IsValidSubList(InPageListReference))
1921   Объявляет — const int32 Removed = GetSubList(InPageListReference).PageIds.RemoveAll([InPages](const int32& PageId) { return InPages.Contains(PageId); });
1926   Если (Removed > 0)
1928     Вызывает GetOnPageListChanged().Broadcast({this, InPageListReference, EAvaRundownPageListChange::RemovedPages, InPages})
1931   Возвращает Removed
1934 Возвращает 0
```

<a id="sym-837009"></a>

## UAvaRundown::RemovePagesFromSubList::__anon1f502c730d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1922 · function

```
UAvaRundown::RemovePagesFromSubList::__anon1f502c730d02(const int32& PageId)
```

Лямбда AST · строки 1922–1924

```
1921 Захват лямбды — [InPages]
1923 Возвращает InPages.Contains(PageId)
```

<a id="sym-837010"></a>

## UE::AvaMedia::Rundown::Private::FindPlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1939 · function

```
const UAvaPlayableGroup * UE::AvaMedia::Rundown::Private::FindPlayableGroup(const UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 1939–1960

```
1941 Если (!InPagePlayer)
1943   Возвращает nullptr
1946 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InPagePlayer->InstancePlayers)
1948   Если (InstancePlayer->IsPlaying())
1950     Если (const UAvaPlayable* const Playable = InstancePlayer->Playback->GetFirstPlayable())
1952       Если (const UAvaPlayableGroup* const PlayableGroup = Playable->GetPlayableGroup())
1954         Возвращает PlayableGroup
1959 Возвращает nullptr
```

<a id="sym-837011"></a>

## UAvaRundown::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1963 · function

```
UTextureRenderTarget2D * UAvaRundown::GetPreviewRenderTarget(const FName & InPreviewChannel) const
```

AST · строки 1963–1991

```
1968 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1969 Объявляет — const FAvaBroadcastOutputChannel& OutputChannel = Broadcast.GetCurrentProfile().GetChannel(InPreviewChannel);
1970 Если (OutputChannel.IsValidChannel())
1972   Возвращает OutputChannel.GetCurrentRenderTarget(true)
1978 Объявляет — using namespace UE::AvaMedia::Rundown::Private;
1979 Перебор — for (const TObjectPtr<UAvaRundownPagePlayer>& PagePlayer : PagePlayers)
1981   Если (PagePlayer->bIsPreview && PagePlayer->ChannelName == InPreviewChannel)
1983     Если (const UAvaPlayableGroup* PlayableGroup = FindPlayableGroup(PagePlayer))
1985       Возвращает PlayableGroup->IsRenderTargetReady() ? PlayableGroup->GetRenderTarget() : nullptr
1990 Возвращает nullptr
```

<a id="sym-837012"></a>

## UAvaRundown::GetDefaultPreviewChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 1993 · function

```
FName UAvaRundown::GetDefaultPreviewChannelName()
```

AST · строки 1993–1998

```
1996 Объявляет — const UAvaMediaSettings& Settings = UAvaMediaSettings::Get();
1997 Возвращает !Settings.PreviewChannelName.IsEmpty() ? FName(Settings.PreviewChannelName) : UE::AvaMedia::Playback::DefaultPreviewChannelName
```

<a id="sym-837013"></a>

## UAvaRundown::OnParentWordBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2000 · function

```
void UAvaRundown::OnParentWordBeginTearDown()
```

Передаёт управление PagePlayers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2000–2003

```
2002 Вызывает PagePlayers.Reset()
```

<a id="sym-837014"></a>

## UE::AvaMedia::Rundown::Private::MakeControllerEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2015 · function

```
TSharedRef<FAvaPlayableRemoteControlValues> UE::AvaMedia::Rundown::Private::MakeControllerEvents(TConstArrayView<FGuid> InRcItemIds,const FAvaPlayableRemoteControlValues & InPageValues)
```

AST · строки 2015–2035

```
2018 Объявляет — TSharedRef<FAvaPlayableRemoteControlValues> ControllerEvents = MakeShared<FAvaPlayableRemoteControlValues>();
2020 Перебор — for (const FGuid& ItemId : InRcItemIds)
2023   Если (const FAvaPlayableRemoteControlValue* ControllerValue = InPageValues.GetControllerValue(ItemId))
2025     Вызывает ControllerEvents->SetControllerValue(ItemId, *ControllerValue)
2027   Иначе
2030     Вызывает ControllerEvents->SetControllerValue(ItemId, FAvaPlayableRemoteControlValue())
2034 Возвращает ControllerEvents
```

<a id="sym-837015"></a>

## UAvaRundown::PushRuntimeRemoteControlEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2038 · function

```
bool UAvaRundown::PushRuntimeRemoteControlEvents(TConstArrayView<FGuid> InControllerIds,int32 InPageId,bool bInPushToProgram,bool bInPushToPreview,FName InPreviewChannelName)
```

AST · строки 2038–2090

```
2040 Объявляет — const FAvaRundownPage& Page = GetPage(InPageId);
2041 Если (!Page.IsValidPage())
2043   Возвращает false
2046 Объявляет — bool bValuesPushed = false;
2047 Объявляет — TSharedPtr<FAvaPlayableRemoteControlValues> ControllerEvents;
2049 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : PagePlayers)
2051   Если (PagePlayer->PageId != InPageId)
2053     Переходит к следующей итерации — continue;
2056   Если (PagePlayer->bIsPreview)
2059     Если (!bInPushToPreview || (!InPreviewChannelName.IsNone() && PagePlayer->ChannelFName != InPreviewChannelName))
2061       Переходит к следующей итерации — continue;
2064   Иначе
2066     Если (!bInPushToProgram)
2068       Переходит к следующей итерации — continue;
2073   Если (!ControllerEvents.IsValid())
2075     Объявляет — using namespace UE::AvaMedia::Rundown::Private;
2076     Записывает в ControllerEvents значение MakeControllerEvents(InControllerIds, Page.GetRemoteControlValues())
2079   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PagePlayer->GetNumInstancePlayers(); ++InstanceIndex)
2081     Если (UAvaPlaybackGraph* Playback = PagePlayer->GetPlayback(InstanceIndex))
2083       Объявляет — constexpr EAvaPlayableRCUpdateFlags UpdateFlags = EAvaPlayableRCUpdateFlags::ExecuteControllerBehaviors | EAvaPlayableRCUpdateFlags::ControllerValuesAsEvents;
2084       Вызывает Playback->PushRemoteControlValues(PagePlayer->GetSourceAssetPath(InstanceIndex), PagePlayer->ChannelName, ControllerEvents.ToSharedRef(), UpdateFlags)
2085       Записывает в bValuesPushed значение true
2089 Возвращает bValuesPushed
```

<a id="sym-837016"></a>

## UAvaRundown::PushRuntimeRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2093 · function

```
bool UAvaRundown::PushRuntimeRemoteControlValues(int32 InPageId,bool bInIsPreview,const FName & InPreviewChannelName) const
```

AST · строки 2093–2128

```
2095 Объявляет — const FAvaRundownPage& Page = GetPage(InPageId);
2096 Если (!Page.IsValidPage())
2098   Возвращает false
2101 Объявляет — bool bValuesPushed = false;
2102 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : PagePlayers)
2104   Если (PagePlayer->PageId != InPageId || PagePlayer->bIsPreview != bInIsPreview)
2106     Переходит к следующей итерации — continue;
2110   Если (bInIsPreview && !InPreviewChannelName.IsNone() && PagePlayer->ChannelFName != InPreviewChannelName)
2112     Переходит к следующей итерации — continue;
2115   Объявляет — TSharedRef<FAvaPlayableRemoteControlValues> SharedRCValues = MakeShared<FAvaPlayableRemoteControlValues>(Page.GetRemoteControlValues());
2116   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PagePlayer->GetNumInstancePlayers(); ++InstanceIndex)
2118     Если (UAvaPlaybackGraph* Playback = PagePlayer->GetPlayback(InstanceIndex))
2121       Объявляет — constexpr EAvaPlayableRCUpdateFlags UpdateFlags = EAvaPlayableRCUpdateFlags::ExecuteControllerBehaviors;
2122       Вызывает Playback->PushRemoteControlValues(PagePlayer->GetSourceAssetPath(InstanceIndex), PagePlayer->ChannelName, SharedRCValues, UpdateFlags)
2123       Записывает в bValuesPushed значение true
2127 Возвращает bValuesPushed
```

<a id="sym-837017"></a>

## UAvaRundown::NotifyPageRemoteControlValueChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2133 · function

```
void UAvaRundown::NotifyPageRemoteControlValueChanged(int32 InPageId,EAvaPlayableRemoteControlChanges InRemoteControlChanges)
```

AST · строки 2133–2145

```
2137 Если (EnumHasAnyFlags(InRemoteControlChanges, EAvaPlayableRemoteControlChanges::EntityValues))
2142   Вызывает PushRuntimeRemoteControlValues(InPageId, /*bInIsPreview*/ true)
2144 Вызывает OnPagesChanged.Broadcast(this, GetPage(InPageId), EAvaRundownPageChanges::RemoteControlValues)
```

<a id="sym-837018"></a>

## UAvaRundown::NotifyPIEEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2148 · function

```
void UAvaRundown::NotifyPIEEnded(const bool)
```

Передаёт управление OnParentWordBeginTearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2148–2152

```
2151 Вызывает OnParentWordBeginTearDown()
```

<a id="sym-837019"></a>

## UAvaRundown::GetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2155 · function

```
FAvaPlaybackManager & UAvaRundown::GetPlaybackManager() const
```

Границы Ctags · строки 2155–2158

```
2157 Возвращает IAvaMediaModule::Get().GetLocalPlaybackManager()
```

<a id="sym-837020"></a>

## UAvaRundown::AddPageFromTemplateInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2160 · function

```
int32 UAvaRundown::AddPageFromTemplateInternal(int32 InTemplateId,const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams,const FAvaRundownPageInsertPosition & InInsertAt)
```

AST · строки 2160–2207

```
2162 Объявляет — const int32* TemplateIndex = TemplatePages.PageIndices.Find(InTemplateId);
2164 Если (!TemplateIndex)
2166   Возвращает FAvaRundownPage::InvalidPageId
2169 Объявляет — const int32 NewId = GenerateUniquePageId(InIdGeneratorParams);
2171 Объявляет — int32 ExistingPageIndex = INDEX_NONE;
2173 Если (InInsertAt.IsValid())
2175   Если (const int32* ExistingPageIndexPtr = InstancedPages.PageIndices.Find(InInsertAt.AdjacentId))
2177     Записывает в ExistingPageIndex значение *ExistingPageIndexPtr
2181 Если (InInsertAt.IsAddBelow() && InstancedPages.Pages.IsValidIndex(ExistingPageIndex))
2183   Операция — ++ExistingPageIndex
2186 Объявляет — int32 NewIndex = INDEX_NONE;
2188 Если (InstancedPages.Pages.IsValidIndex(ExistingPageIndex))
2190   Вызывает InstancedPages.Pages.Insert(TemplatePages.Pages[*TemplateIndex], ExistingPageIndex)
2191   Записывает в NewIndex значение ExistingPageIndex
2194   Вызывает InstancedPages.PostInsertRefreshPageIndices(ExistingPageIndex + 1)
2196 Иначе
2198   Вызывает InstancedPages.Pages.Emplace(TemplatePages.Pages[*TemplateIndex])
2199   Записывает в NewIndex значение InstancedPages.Pages.Num() - 1
2202 Вызывает InstancedPages.PageIndices.Emplace(NewId, NewIndex)
2203 Вызывает TemplatePages.Pages[*TemplateIndex].Instances.Add(NewId)
2204 Вызывает InitializePage(InstancedPages.Pages[NewIndex], NewId, InTemplateId)
2206 Возвращает NewId
```

<a id="sym-837021"></a>

## UAvaRundown::InitializePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2209 · function

```
void UAvaRundown::InitializePage(FAvaRundownPage & InOutPage,int32 InPageId,int32 InTemplateId) const
```

AST · строки 2209–2217

```
2211 Записывает в InOutPage.PageId значение InPageId
2212 Записывает в InOutPage.TemplateId значение InTemplateId
2213 Вызывает InOutPage.CombinedTemplateIds.Empty()
2214 Вызывает InOutPage.InstancedCommands.Empty()
2215 Вызывает InOutPage.SetPageFriendlyName(FText::GetEmpty())
2216 Вызывает InOutPage.UpdatePageSummary(this)
```

<a id="sym-837022"></a>

## UAvaRundown::IsChannelTypeCompatibleForRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2219 · function

```
bool UAvaRundown::IsChannelTypeCompatibleForRequest(const FAvaRundownPage & InSelectedPage,bool bInIsPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

AST · строки 2219–2289

```
2222 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2223 Если (bInIsPreview)
2226   Если (Broadcast.GetCurrentProfile().GetChannel(InPreviewChannelName).IsValidChannel() && Broadcast.GetChannelType(InPreviewChannelName) != EAvaBroadcastChannelType::Preview)
2229     Если (OutFailureReason)
2231       Записывает в *OutFailureReason значение FString::Printf(TEXT("Channel \"%s\" is not a \"preview\" channel in profile \"%s\"."), *InPreviewChannelName.ToString(), *Broadcast.GetCurrentProfileName().ToString())
2234     Возвращает false
2237 Иначе
2239   Объявляет — const FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannel(InSelectedPage.GetChannelName());
2240   Если (!Channel.IsValidChannel())
2242     Если (OutFailureReason)
2244       Записывает в *OutFailureReason значение FString::Printf(TEXT("Channel \"%s\" is not a valid channel in \"%s\" profile."), *InSelectedPage.GetChannelName().ToString(), *Broadcast.GetCurrentProfileName().ToString())
2247     Возвращает false
2249   Если (Broadcast.GetChannelType(InSelectedPage.GetChannelName()) != EAvaBroadcastChannelType::Program)
2251     Если (OutFailureReason)
2253       Записывает в *OutFailureReason значение FString::Printf(TEXT("Channel \"%s\" is not a \"program\" channel in profile \"%s\"."), *InSelectedPage.GetChannelName().ToString(), *Broadcast.GetCurrentProfileName().ToString())
2256     Возвращает false
2260   Объявляет — bool bHasOfflineOutput = false;
2261   Объявляет — bool bHasLocalOutput = false;
2262   Объявляет — const TArray<UMediaOutput*>& Outputs = Channel.GetMediaOutputs();
2263   Перебор — for (const UMediaOutput* Output : Outputs)
2265     Если (Channel.IsMediaOutputRemote(Output) && Channel.GetMediaOutputState(Output) == EAvaBroadcastOutputState::Offline)
2267       Записывает в bHasOfflineOutput значение true
2269     Иначе
2271       Записывает в bHasLocalOutput значение true
2272       Выходит из ближайшего цикла или switch — break;
2278   Если (bHasOfflineOutput && !bHasLocalOutput)
2280     Если (OutFailureReason)
2282       Записывает в *OutFailureReason значение FString::Printf(TEXT("Channel \"%s\" is offline."), *InSelectedPage.GetChannelName().ToString())
2285     Возвращает false
2288 Возвращает true
```

<a id="sym-837023"></a>

## UAvaRundown::OnPlayPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2291 · function

```
void UAvaRundown::OnPlayPages(const TArray<int32> & InPlayedPageIds,EAvaRundownPagePlayType InPlayType,FName InPreviewChannelName,EAvaRundownPagePlaySource InSource)
```

AST · строки 2291–2374

```
2293 Если (InPlayedPageIds.IsEmpty())
2295   Завершает вызов без значения
2298 Ветка препроцессора — #if WITH_EDITOR
2299   Если (FEngineAnalytics::IsAvailable())
2301     Объявляет — const bool bIsPreview = UE::AvaRundown::IsPreviewPlayType(InPlayType);
2303     Объявляет — const FAvaBroadcastProfile& Profile = UAvaBroadcast::Get().GetCurrentProfile();
2305     Объявляет — int32 ChannelCount = 0;
2306     Объявляет — FString ChannelStatuses;
2307     Объявляет — FString MediaOutputs;
2310     Объявляет — auto OnPreAppendString = [](FString& OutString, const TCHAR* InDelimiter) { if (!OutString.IsEmpty()) { OutString += InDelimiter; } };
2318     Объявляет — auto GatherChannelMediaOutputs = [&OnPreAppendString](TConstArrayView<UMediaOutput*> InMediaOutputs) { FString ChannelMediaOutputs; for (UMediaOutput* MediaOutput : InMediaOutputs) { if (MediaOutput) { OnPreAppendString(ChannelMediaOutputs, TEXT("|")); ChannelMediaOutputs += MediaOutput->GetClass()->GetName(); } } return ChannelMediaOutputs; };
2332     Если (bIsPreview)
2334       Объявляет — const FAvaBroadcastOutputChannel& PreviewChannel = Profile.GetChannel(InPreviewChannelName);
2335       Обновляет ChannelStatuses операцией += с StaticEnum<EAvaBroadcastChannelState>()->GetNameStringByValue(static_cast<int64>(PreviewChannel.GetState()))
2336       Обновляет MediaOutputs операцией += с GatherChannelMediaOutputs(PreviewChannel.GetMediaOutputs())
2337       Записывает в ChannelCount значение 1
2339     Иначе
2341       Объявляет — TArray<const FAvaBroadcastOutputChannel*, TInlineAllocator<1>> Channels;
2342       Перебор — for (int32 PageId : InPlayedPageIds)
2344         Объявляет — const FAvaRundownPage& SelectedPage = GetPage(PageId);
2345         Вызывает Channels.AddUnique(&Profile.GetChannel(SelectedPage.GetChannelName()))
2347       Записывает в ChannelCount значение Channels.Num()
2353       Перебор — for (const FAvaBroadcastOutputChannel* Channel : Channels)
2355         Вызывает OnPreAppendString(ChannelStatuses, TEXT(","))
2356         Обновляет ChannelStatuses операцией += с StaticEnum<EAvaBroadcastChannelState>()->GetNameStringByValue(static_cast<int64>(Channel->GetState()))
2358         Вызывает OnPreAppendString(MediaOutputs, TEXT(","))
2359         Обновляет MediaOutputs операцией += с GatherChannelMediaOutputs(Channel->GetMediaOutputs())
2363     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
2364     Вызывает Attributes.Reserve(6)
2365     Вызывает Attributes.Emplace(TEXT("PlayType"), StaticEnum<EAvaRundownPagePlayType>()->GetNameStringByValue(static_cast<int64>(InPlayType)))
2366     Вызывает Attributes.Emplace(TEXT("Source"), StaticEnum<EAvaRundownPagePlaySource>()->GetNameStringByValue(static_cast<int64>(InSource)))
2367     Вызывает Attributes.Emplace(TEXT("PageCount"), FString::FromInt(InPlayedPageIds.Num()))
2368     Вызывает Attributes.Emplace(TEXT("ChannelCount"), FString::FromInt(ChannelCount))
2369     Вызывает Attributes.Emplace(TEXT("ChannelStatuses"), ChannelStatuses)
2370     Вызывает Attributes.Emplace(TEXT("MediaOutputs"), MediaOutputs)
2371     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.Rundown.Play"), Attributes)
```

<a id="sym-837024"></a>

## UAvaRundown::OnPlayPages::__anon1f502c730e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2311 · function

```
UAvaRundown::OnPlayPages::__anon1f502c730e02(FString& OutString, const TCHAR* InDelimiter)
```

Лямбда AST · строки 2311–2316

```
2310 Захват лямбды — []
2312 Если (!OutString.IsEmpty())
2314   Обновляет OutString операцией += с InDelimiter
```

<a id="sym-837025"></a>

## UAvaRundown::OnPlayPages::__anon1f502c730f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2319 · function

```
UAvaRundown::OnPlayPages::__anon1f502c730f02(TConstArrayView<UMediaOutput*> InMediaOutputs)
```

Лямбда AST · строки 2319–2330

```
2318 Захват лямбды — [&OnPreAppendString]
2320 Объявляет — FString ChannelMediaOutputs;
2321 Перебор — for (UMediaOutput* MediaOutput : InMediaOutputs)
2323   Если (MediaOutput)
2325     Вызывает OnPreAppendString(ChannelMediaOutputs, TEXT("|"))
2326     Обновляет ChannelMediaOutputs операцией += с MediaOutput->GetClass()->GetName()
2329 Возвращает ChannelMediaOutputs
```

<a id="sym-837026"></a>

## UAvaRundown::AddPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2376 · function

```
void UAvaRundown::AddPagePlayer(UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 2376–2380

```
2378 Вызывает PagePlayers.Add(InPagePlayer)
2379 Вызывает OnPagePlayerAdded.Broadcast(this, InPagePlayer)
```

<a id="sym-837027"></a>

## UAvaRundown::MakePageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2382 · function

```
IAvaRundownPageLoadingManager & UAvaRundown::MakePageLoadingManager()
```

Границы Ctags · строки 2382–2386

```
2384 Записывает в PageLoadingManager значение MakeUnique<FAvaRundownPageLoadingManager>(this)
2385 Возвращает *PageLoadingManager
```

<a id="sym-837028"></a>

## UE::AvaMedia::Rundown::Private::ArePageRCValuesEqualForSubTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2390 · function

```
bool UE::AvaMedia::Rundown::Private::ArePageRCValuesEqualForSubTemplate(const FAvaRundownPage & InSubTemplate,const FAvaRundownPage & InPage,const FAvaRundownPage & InOtherPage)
```

AST · строки 2390–2404

```
2394 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& EntityEntry : InSubTemplate.GetRemoteControlValues().EntityValues)
2396   Объявляет — const FAvaPlayableRemoteControlValue* Value = InPage.GetRemoteControlEntityValue(EntityEntry.Key);
2397   Объявляет — const FAvaPlayableRemoteControlValue* OtherValue = InOtherPage.GetRemoteControlEntityValue(EntityEntry.Key);
2398   Если (!Value || !OtherValue || !Value->IsSameValueAs(*OtherValue))
2400     Возвращает false
2403 Возвращает true
```

<a id="sym-837029"></a>

## UE::AvaMedia::Rundown::Private::ArePageRCValuesEqualForSubTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2406 · function

```
bool UE::AvaMedia::Rundown::Private::ArePageRCValuesEqualForSubTemplate(const FAvaRundownPage & InSubTemplate,const FAvaRundownPage & InPage,const UAvaRundownPlaybackInstancePlayer * InInstancePlayer)
```

AST · строки 2406–2420

```
2408 Если (InInstancePlayer && InInstancePlayer->GetPagePlayer())
2410   Если (UAvaRundown* Rundown = InInstancePlayer->GetPagePlayer()->GetRundown())
2412     Объявляет — const FAvaRundownPage PlayingPage = Rundown->GetPage(InInstancePlayer->GetPagePlayer()->PageId);
2413     Если (PlayingPage.IsValidPage())
2415       Возвращает ArePageRCValuesEqualForSubTemplate(InSubTemplate, InPage, PlayingPage)
2419 Возвращает false
```

<a id="sym-837030"></a>

## UE::AvaMedia::Rundown::Private::FindExistingInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2432 · function

```
UAvaRundownPlaybackInstancePlayer * UE::AvaMedia::Rundown::Private::FindExistingInstancePlayer(const UAvaRundown * InRundown,const FAvaRundownPage & InPageToPlay,const FAvaRundownPage & InTemplate,int32 InSubPageIndex,bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 2432–2504

```
2440 Объявляет — const FAvaRundownPage& SubTemplate = InTemplate.GetTemplate(InRundown, InSubPageIndex);
2442 Если (!SubTemplate.IsValidPage())
2444   Возвращает nullptr
2447 Перебор — for (const TObjectPtr<UAvaRundownPagePlayer>& PagePlayer : InRundown->GetPagePlayers())
2450   Если (!PagePlayer || PagePlayer->bIsPreview != bInIsPreview)
2452     Переходит к следующей итерации — continue;
2456   Если (bInIsPreview && PagePlayer->ChannelName != InPreviewChannelName)
2458     Переходит к следующей итерации — continue;
2462   Если (!bInIsPreview && PagePlayer->ChannelFName != InPageToPlay.GetChannelName())
2464     Переходит к следующей итерации — continue;
2467   Объявляет — const FAvaRundownPage& PlayingPage = InRundown->GetPage(PagePlayer->PageId);
2469   Если (!PlayingPage.IsValidPage())
2471     Переходит к следующей итерации — continue;
2474   Объявляет — const FAvaRundownPage& PlayingTemplate = PlayingPage.ResolveTemplate(InRundown);
2476   Если (!PlayingTemplate.IsValidPage())
2478     Переходит к следующей итерации — continue;
2482   Если (PlayingTemplate.IsComboTemplate())
2484     Если (!PlayingTemplate.GetCombinedTemplateIds().Contains(SubTemplate.GetPageId()))
2486       Переходит к следующей итерации — continue;
2489   Иначе
2489     Если (PlayingTemplate.GetPageId() != SubTemplate.GetPageId())
2491       Переходит к следующей итерации — continue;
2496   Объявляет — UAvaRundownPlaybackInstancePlayer* InstancePlayer = PagePlayer->FindInstancePlayerByAssetPath(SubTemplate.GetAssetPath(InRundown));
2497   Если (InstancePlayer && InstancePlayer->PlaybackInstance)
2499     Возвращает InstancePlayer
2503 Возвращает nullptr
```

<a id="sym-837031"></a>

## UAvaRundown::PlayPageWithTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2507 · function

```
bool UAvaRundown::PlayPageWithTransition(FAvaRundownPageTransitionBuilder & InBuilder,const FAvaRundownPage & InPage,EAvaRundownPagePlayType InPlayType,bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 2507–2653

```
2509 Объявляет — using namespace UE::AvaMedia::Rundown::Private;
2512 Если (InPage.HasCommands(this))
2514   Объявляет — const FName ChannelName = bInIsPreview ? InPreviewChannelName : InPage.GetChannelName();
2515   Объявляет — FAvaRundownPageCommandContext PageCommandContext = {*this, InPage, ChannelName};
2517   Вызывает InPage.ForEachInstancedCommands( [&InBuilder, &PageCommandContext](const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage) { InCommand.ExecuteOnPlay(InBuilder, PageCommandContext); }, this, /*bInDirectOnly*/ false)
2525   Если (!InPage.HasAssets(*this))
2527     Возвращает true
2532 Объявляет — UAvaRundownPagePlayer* NewPagePlayer = NewObject<UAvaRundownPagePlayer>(this);
2534 Если (!NewPagePlayer || !NewPagePlayer->Initialize(this, InPage, bInIsPreview, InPreviewChannelName))
2536   Возвращает false
2543 Если (const UAvaRundownPageTransition* ExistingPageTransition = InBuilder.FindTransition(NewPagePlayer))
2546   Если (InPage.HasTransitionLogic(this))
2548     Если (ExistingPageTransition->HasEnterPagesWithNoTransitionLogic())
2550       Возвращает false
2556     Перебор — for (const FAvaTagHandle& TagHandle : InPage.GetTransitionLayers(this))
2558       Если (ExistingPageTransition->ContainsTransitionLayer(TagHandle.TagId))
2560         Возвращает false
2565   Иначе
2565     Если (ExistingPageTransition->HasEnterPages())
2567       Возвращает false
2572 Объявляет — const int32 NumTemplates = InPage.GetNumTemplates(this);
2573 Вызывает NewPagePlayer->InstancePlayers.Reserve(NumTemplates)
2575 Объявляет — const FAvaRundownPage& Template = InPage.ResolveTemplate(this);
2577 Объявляет — const UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::Get();
2578 Объявляет — const bool bBypassTransitionOnSameValues = Template.IsComboTemplate() ? AvaMediaSettings.bEnableComboTemplateSpecialLogic : AvaMediaSettings.bEnableSingleTemplateSpecialLogic;
2585 Объявляет — const bool bAllowReuse = InPlayType != EAvaRundownPagePlayType::PreviewFromFrame || AvaMediaSettings.bAllowReuseInPreviewFrame;
2587 Объявляет — TSet<FGuid> InstancesBypassingTransition;
2588 Объявляет — TSet<FGuid> ReusedInstances;
2590 Цикл — for (int32 SubPageIndex = 0; SubPageIndex < NumTemplates; ++SubPageIndex)
2592   Объявляет — bool bUsingExistingInstancePlayer = false;
2594   Объявляет — const FAvaRundownPage& SubTemplate = Template.GetTemplate(this, SubPageIndex);
2597   Если (bBypassTransitionOnSameValues || SubTemplate.GetTransitionMode(this) == EAvaTransitionInstancingMode::Reuse)
2600     Объявляет — UAvaRundownPlaybackInstancePlayer* InstancePlayer = FindExistingInstancePlayer(this, InPage, Template, SubPageIndex, bInIsPreview, InPreviewChannelName);
2603     Если (InstancePlayer && InstancePlayer->PlaybackInstance)
2605       Если (bBypassTransitionOnSameValues && ArePageRCValuesEqualForSubTemplate(SubTemplate, InPage, InstancePlayer))
2608         Вызывает InstancesBypassingTransition.Add(InstancePlayer->GetPlaybackInstanceId())
2609         Записывает в bUsingExistingInstancePlayer значение true
2611       Иначе
2611         Если (bAllowReuse && SubTemplate.GetTransitionMode(this) == EAvaTransitionInstancingMode::Reuse)
2613           Вызывает ReusedInstances.Add(InstancePlayer->GetPlaybackInstanceId())
2614           Записывает в bUsingExistingInstancePlayer значение true
2617       Если (bUsingExistingInstancePlayer)
2619         Вызывает NewPagePlayer->AddInstancePlayer(InstancePlayer)
2622         Вызывает UAvaRundownPagePlayer::SetInstanceUserDataFromPage(*InstancePlayer->PlaybackInstance, InPage)
2627   Если (!bUsingExistingInstancePlayer)
2629     Вызывает NewPagePlayer->LoadInstancePlayer(SubPageIndex, FGuid())
2633 Если (NewPagePlayer->IsLoaded())
2635   Если (UAvaRundownPageTransition* PageTransition = InBuilder.FindOrAddTransition(NewPagePlayer))
2637     Если (PageTransition->AddEnterPage(NewPagePlayer))
2639       Вызывает PageTransition->InstancesBypassingTransition.Append(InstancesBypassingTransition)
2640       Вызывает PageTransition->ReusedInstances.Append(ReusedInstances)
2641       Записывает в PageTransition->bIsPreviewFrameTransition значение (InPlayType == EAvaRundownPagePlayType::PreviewFromFrame)
2643       Вызывает AddPagePlayer(NewPagePlayer)
2647       Вызывает NewPagePlayer->Play(InPlayType)
2648       Возвращает true
2652 Возвращает false
```

<a id="sym-837032"></a>

## UAvaRundown::PlayPageWithTransition::__anon1f502c731002

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2519 · function

```
UAvaRundown::PlayPageWithTransition::__anon1f502c731002(const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage)
```

Лямбда AST · строки 2519–2521

```
2518 Захват лямбды — [&InBuilder, &PageCommandContext]
2520 Вызывает InCommand.ExecuteOnPlay(InBuilder, PageCommandContext)
```

<a id="sym-837033"></a>

## UAvaRundown::StopPageNoTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2655 · function

```
bool UAvaRundown::StopPageNoTransition(const FAvaRundownPage & InPage,bool bInPreview,const FName & InPreviewChannelName)
```

AST · строки 2655–2664

```
2657 Если (UAvaRundownPagePlayer* PagePlayer = FindPlayerForPage(InPage.GetPageId(), bInPreview, InPreviewChannelName))
2659   Объявляет — const bool bPlayerStopped = PagePlayer->Stop();
2660   Вызывает RemoveStoppedPagePlayers()
2661   Возвращает bPlayerStopped
2663 Возвращает false
```

<a id="sym-837034"></a>

## UAvaRundown::StopPageWithTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2666 · function

```
bool UAvaRundown::StopPageWithTransition(FAvaRundownPageTransitionBuilder & InBuilder,const FAvaRundownPage & InPage,bool bInPreview,const FName & InPreviewChannelName)
```

AST · строки 2666–2677

```
2668 Если (UAvaRundownPagePlayer* PagePlayer = FindPlayerForPage(InPage.GetPageId(), bInPreview, InPreviewChannelName))
2670   Если (UAvaRundownPageTransition* PageTransition = InBuilder.FindOrAddTransition(PagePlayer))
2672     Вызывает PageTransition->AddExitPage(PagePlayer)
2673     Возвращает true
2676 Возвращает false
```

<a id="sym-837035"></a>

## UAvaRundown::GetNextFromPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2679 · function

```
const FAvaRundownPage & UAvaRundown::GetNextFromPages(const TArray<FAvaRundownPage> & InPages,int32 InStartingIndex) const
```

Границы Ctags · строки 2679–2706

```
2681 Если (InPages.IsEmpty())
2683   Возвращает FAvaRundownPage::NullPage
2686 Объявляет — int32 NextIndex = InStartingIndex;
2687 Объявляет — const FAvaRundownPage& CurrentPage = InPages[InStartingIndex];
2688 Тело цикла — do
2690   Если (InPages.IsValidIndex(++NextIndex))
2692     Объявляет — const FAvaRundownPage& NextPage = InPages[NextIndex];
2693     Если (NextPage.GetChannelName() == CurrentPage.GetChannelName())
2695       Возвращает NextPage
2698   Иначе
2700     Записывает в NextIndex значение FAvaRundownPage::InvalidPageId
2688 Условие продолжения — (NextIndex != InStartingIndex)
2705 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-837036"></a>

## UAvaRundown::GetNextFromPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2708 · function

```
FAvaRundownPage & UAvaRundown::GetNextFromPages(TArray<FAvaRundownPage> & InPages,int32 InStartingIndex) const
```

Границы Ctags · строки 2708–2735

```
2710 Если (InPages.IsEmpty())
2712   Возвращает FAvaRundownPage::NullPage
2715 Объявляет — int32 NextIndex = InStartingIndex;
2716 Объявляет — const FAvaRundownPage& CurrentPage = InPages[InStartingIndex];
2717 Тело цикла — do
2719   Если (InPages.IsValidIndex(++NextIndex))
2721     Объявляет — FAvaRundownPage& NextPage = InPages[NextIndex];
2722     Если (NextPage.GetChannelName() == CurrentPage.GetChannelName())
2724       Возвращает NextPage
2727   Иначе
2729     Записывает в NextIndex значение FAvaRundownPage::InvalidPageId
2717 Условие продолжения — (NextIndex != InStartingIndex)
2734 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-837037"></a>

## UAvaRundown::GetNextFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2737 · function

```
const FAvaRundownPage & UAvaRundown::GetNextFromSubList(const TArray<int32> & InSubListIds,int32 InStartingIndex) const
```

Границы Ctags · строки 2737–2764

```
2739 Если (InSubListIds.IsEmpty())
2741   Возвращает FAvaRundownPage::NullPage
2744 Объявляет — int32 NextIndex = InStartingIndex;
2745 Объявляет — const FAvaRundownPage& CurrentPage = GetPage(InSubListIds[InStartingIndex]);
2746 Тело цикла — do
2748   Если (InSubListIds.IsValidIndex(++NextIndex))
2750     Объявляет — const FAvaRundownPage& NextPage = GetPage(InSubListIds[NextIndex]);
2751     Если (NextPage.GetChannelName() == CurrentPage.GetChannelName())
2753       Возвращает NextPage
2756   Иначе
2758     Записывает в NextIndex значение FAvaRundownPage::InvalidPageId
2746 Условие продолжения — (NextIndex != InStartingIndex)
2763 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-837038"></a>

## UAvaRundown::GetNextFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2766 · function

```
FAvaRundownPage & UAvaRundown::GetNextFromSubList(const TArray<int32> & InSubListIds,int32 InStartingIndex)
```

Границы Ctags · строки 2766–2793

```
2768 Если (InSubListIds.IsEmpty())
2770   Возвращает FAvaRundownPage::NullPage
2773 Объявляет — int32 NextIndex = InStartingIndex;
2774 Объявляет — const FAvaRundownPage& CurrentPage = GetPage(InSubListIds[InStartingIndex]);
2775 Тело цикла — do
2777   Если (InSubListIds.IsValidIndex(++NextIndex))
2779     Объявляет — FAvaRundownPage& NextPage = GetPage(InSubListIds[NextIndex]);
2780     Если (NextPage.GetChannelName() == CurrentPage.GetChannelName())
2782       Возвращает NextPage
2785   Иначе
2787     Записывает в NextIndex значение FAvaRundownPage::InvalidPageId
2775 Условие продолжения — (NextIndex != InStartingIndex)
2792 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-837039"></a>

## UAvaRundown::GetPageTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2795 · function

```
UAvaRundownPageTransition * UAvaRundown::GetPageTransition(const FGuid & InTransitionId) const
```

AST · строки 2795–2805

```
2797 Перебор — for (UAvaRundownPageTransition* PageTransition : PageTransitions)
2799   Если (PageTransition && PageTransition->GetTransitionId() == InTransitionId)
2801     Возвращает PageTransition
2804 Возвращает nullptr
```

<a id="sym-837040"></a>

## UAvaRundown::CanStartTransitionForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2807 · function

```
bool UAvaRundown::CanStartTransitionForPage(const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

AST · строки 2807–2826

```
2813 Объявляет — const FName ChannelName = bInIsPreview ? InPreviewChannelName : InPage.GetChannelName();
2814 Перебор — for (const UAvaRundownPageTransition* PageTransition : PageTransitions)
2816   Если (PageTransition && PageTransition->GetChannelName() == ChannelName)
2818     Если (OutFailureReason)
2820       Записывает в *OutFailureReason значение FString::Printf(TEXT("Channel %s already has transition: %s"), *ChannelName.ToString(), *PageTransition->GetBriefTransitionDescription())
2822     Возвращает false
2825 Возвращает true
```

<a id="sym-837041"></a>

## UAvaRundown::StopPageTransitionsForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2828 · function

```
int32 UAvaRundown::StopPageTransitionsForPage(const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 2828–2835

```
2833 Объявляет — const FName ChannelName = bInIsPreview ? InPreviewChannelName : InPage.GetChannelName();
2834 Возвращает StopPageTransitionsForChannel(ChannelName)
```

<a id="sym-837042"></a>

## UAvaRundown::StopPageTransitionsForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2837 · function

```
int32 UAvaRundown::StopPageTransitionsForChannel(const FName InChannelName)
```

AST · строки 2837–2843

```
2839 Возвращает StopPageTransitionsByPredicate([InChannelName](UAvaRundownPageTransition* InTransition) { return InTransition->GetChannelName() == InChannelName; })
```

<a id="sym-837043"></a>

## UAvaRundown::StopPageTransitionsForChannel::__anon1f502c731102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2840 · function

```
UAvaRundown::StopPageTransitionsForChannel::__anon1f502c731102(UAvaRundownPageTransition* InTransition)
```

Лямбда AST · строки 2840–2842

```
2839 Захват лямбды — [InChannelName]
2841 Возвращает InTransition->GetChannelName() == InChannelName
```

<a id="sym-837044"></a>

## UAvaRundown::StopPageTransitionsByPredicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2845 · function

```
int32 UAvaRundown::StopPageTransitionsByPredicate(TFunctionRef<bool (UAvaRundownPageTransition *)> InPredicate)
```

AST · строки 2845–2874

```
2847 Объявляет — TArray<UAvaRundownPageTransition*> TransitionsToStop;
2848 Вызывает TransitionsToStop.Reserve(PageTransitions.Num())
2852 Перебор — for (UAvaRundownPageTransition* PageTransition : PageTransitions)
2854   Если (PageTransition && InPredicate(PageTransition))
2856     Вызывает TransitionsToStop.Add(PageTransition)
2860 Перебор — for (UAvaRundownPageTransition* Transition : TransitionsToStop)
2862   Вызывает Transition->Stop()
2866   Если (PageTransitions.Contains(Transition))
2868     Вызывает UE_LOGF(LogAvaRundown, Warning, "A page transition was not properly cleaned up.")
2869     Вызывает PageTransitions.Remove(Transition)
2873 Возвращает TransitionsToStop.Num()
```

<a id="sym-837045"></a>

## UAvaRundown::FindPlayerForProgramPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2876 · function

```
UAvaRundownPagePlayer * UAvaRundown::FindPlayerForProgramPage(int32 InPageId) const
```

AST · строки 2876–2883

```
2878 Объявляет — const TObjectPtr<UAvaRundownPagePlayer>* FoundPlayer = PagePlayers.FindByPredicate([InPageId](const UAvaRundownPagePlayer* InPagePlayer) { return InPagePlayer->PageId == InPageId && !InPagePlayer->bIsPreview; });
2882 Возвращает FoundPlayer ? *FoundPlayer : nullptr
```

<a id="sym-837046"></a>

## UAvaRundown::FindPlayerForProgramPage::__anon1f502c731202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2879 · function

```
UAvaRundown::FindPlayerForProgramPage::__anon1f502c731202(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 2879–2881

```
2878 Захват лямбды — [InPageId]
2880 Возвращает InPagePlayer->PageId == InPageId && !InPagePlayer->bIsPreview
```

<a id="sym-837047"></a>

## UAvaRundown::FindPlayerForPreviewPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2885 · function

```
UAvaRundownPagePlayer * UAvaRundown::FindPlayerForPreviewPage(int32 InPageId,const FName & InPreviewChannelFName) const
```

AST · строки 2885–2892

```
2887 Объявляет — const TObjectPtr<UAvaRundownPagePlayer>* FoundPlayer = PagePlayers.FindByPredicate([InPageId, InPreviewChannelFName](const UAvaRundownPagePlayer* InPagePlayer) { return InPagePlayer->PageId == InPageId && InPagePlayer->bIsPreview && InPagePlayer->ChannelFName == InPreviewChannelFName; });
2891 Возвращает FoundPlayer ? *FoundPlayer : nullptr
```

<a id="sym-837048"></a>

## UAvaRundown::FindPlayerForPreviewPage::__anon1f502c731302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2888 · function

```
UAvaRundown::FindPlayerForPreviewPage::__anon1f502c731302(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 2888–2890

```
2887 Захват лямбды — [InPageId, InPreviewChannelFName]
2889 Возвращает InPagePlayer->PageId == InPageId && InPagePlayer->bIsPreview && InPagePlayer->ChannelFName == InPreviewChannelFName
```

<a id="sym-837049"></a>

## UAvaRundown::FindPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2894 · function

```
UAvaRundownPagePlayer * UAvaRundown::FindPagePlayer(int32 InPageId,FName InChannelName) const
```

AST · строки 2894–2901

```
2896 Объявляет — const TObjectPtr<UAvaRundownPagePlayer>* FoundPlayer = PagePlayers.FindByPredicate([InPageId, InChannelName](const UAvaRundownPagePlayer* InPagePlayer) { return InPagePlayer->PageId == InPageId && InPagePlayer->ChannelFName == InChannelName; });
2900 Возвращает FoundPlayer ? *FoundPlayer : nullptr
```

<a id="sym-837050"></a>

## UAvaRundown::FindPagePlayer::__anon1f502c731402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2897 · function

```
UAvaRundown::FindPagePlayer::__anon1f502c731402(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 2897–2899

```
2896 Захват лямбды — [InPageId, InChannelName]
2898 Возвращает InPagePlayer->PageId == InPageId && InPagePlayer->ChannelFName == InChannelName
```

<a id="sym-837051"></a>

## UAvaRundown::RemoveStoppedPagePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2903 · function

```
void UAvaRundown::RemoveStoppedPagePlayers()
```

AST · строки 2903–2914

```
2905 Перебор — for (UAvaRundownPagePlayer* PagePlayer : PagePlayers)
2907   Если (PagePlayer && !PagePlayer->IsPlaying())
2909     Вызывает OnPagePlayerRemoving.Broadcast(this, PagePlayer)
2913 Вызывает PagePlayers.RemoveAll([](const UAvaRundownPagePlayer* InPagePlayer) { return !InPagePlayer || InPagePlayer->IsPlaying() == false;})
```

<a id="sym-837052"></a>

## UAvaRundown::RemoveStoppedPagePlayers::__anon1f502c731502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundown.cpp, строка 2913 · function

```
UAvaRundown::RemoveStoppedPagePlayers::__anon1f502c731502(const UAvaRundownPagePlayer* InPagePlayer)
```

Лямбда AST · строки 2913–2913

```
2913 Захват лямбды — []
2913 Возвращает !InPagePlayer || InPagePlayer->IsPlaying() == false
```

<a id="sym-837053"></a>

## UAvaRundownComponent::UAvaRundownComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 10 · function

```
UAvaRundownComponent::UAvaRundownComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-837054"></a>

## UAvaRundownComponent::PlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 16 · function

```
bool UAvaRundownComponent::PlayPage(int32 InPageId)
```

AST · строки 16–23

```
18 Если (Rundown && !Rundown->IsPagePlaying(InPageId))
20   Возвращает Rundown->PlayPage(InPageId, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Component)
22 Возвращает false
```

<a id="sym-837055"></a>

## UAvaRundownComponent::StopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 25 · function

```
bool UAvaRundownComponent::StopPage(int32 InPageId)
```

AST · строки 25–32

```
27 Если (Rundown && Rundown->IsPagePlaying(InPageId))
29   Возвращает Rundown->StopPage(InPageId, EAvaRundownPageStopOptions::Default, false)
31 Возвращает false
```

<a id="sym-837056"></a>

## UAvaRundownComponent::GetNumberOfPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 34 · function

```
int32 UAvaRundownComponent::GetNumberOfPages() const
```

AST · строки 34–37

```
36 Возвращает Rundown ? Rundown->GetInstancedPages().Pages.Num() : 0
```

<a id="sym-837057"></a>

## UAvaRundownComponent::GetPageIdForIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 39 · function

```
int32 UAvaRundownComponent::GetPageIdForIndex(int32 InPageIndex) const
```

AST · строки 39–46

```
41 Если (Rundown && Rundown->GetInstancedPages().Pages.IsValidIndex(InPageIndex))
43   Возвращает Rundown->GetInstancedPages().Pages[InPageIndex].GetPageId()
45 Возвращает 0
```

<a id="sym-837058"></a>

## UAvaRundownComponent::InitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 48 · function

```
void UAvaRundownComponent::InitializeComponent()
```

AST · строки 48–52

```
50 Вызывает Super::InitializeComponent()
51 Вызывает FWorldDelegates::OnWorldBeginTearDown.AddUObject(this, &UAvaRundownComponent::OnWorldBeginTearDown)
```

<a id="sym-837059"></a>

## UAvaRundownComponent::UninitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 54 · function

```
void UAvaRundownComponent::UninitializeComponent()
```

AST · строки 54–58

```
56 Вызывает FWorldDelegates::OnWorldBeginTearDown.RemoveAll(this)
57 Вызывает Super::UninitializeComponent()
```

<a id="sym-837060"></a>

## UAvaRundownComponent::OnWorldBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.cpp, строка 60 · function

```
void UAvaRundownComponent::OnWorldBeginTearDown(UWorld * InWorld)
```

AST · строки 60–72

```
62 Если (InWorld == GetWorld())
64   Вызывает IAvaMediaModule::Get().GetLocalPlaybackManager().OnParentWorldBeginTearDown()
65   Если (Rundown)
69     Вызывает Rundown->OnParentWordBeginTearDown()
```

<a id="sym-837061"></a>

## UAvaRundownComponent::UAvaRundownComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 21 · prototype

```
UAvaRundownComponent::UAvaRundownComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837053)

<a id="sym-837062"></a>

## UAvaRundownComponent::PlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 27 · prototype

```
bool UAvaRundownComponent::PlayPage(int32 InPageId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837054)

<a id="sym-837063"></a>

## UAvaRundownComponent::StopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 30 · prototype

```
bool UAvaRundownComponent::StopPage(int32 InPageId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837055)

<a id="sym-837064"></a>

## UAvaRundownComponent::GetNumberOfPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 33 · prototype

```
int32 UAvaRundownComponent::GetNumberOfPages() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837056)

<a id="sym-837065"></a>

## UAvaRundownComponent::GetPageIdForIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 36 · prototype

```
int32 UAvaRundownComponent::GetPageIdForIndex(int32 InPageIndex) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837057)

<a id="sym-837066"></a>

## UAvaRundownComponent::InitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 38 · prototype

```
void UAvaRundownComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0838.md#sym-837058)

<a id="sym-837067"></a>

## UAvaRundownComponent::UninitializeComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 39 · prototype

```
void UAvaRundownComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0838.md#sym-837059)

<a id="sym-837068"></a>

## UAvaRundownComponent::OnWorldBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownComponent.h, строка 42 · prototype

```
void UAvaRundownComponent::OnWorldBeginTearDown(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0838.md#sym-837060)

<a id="sym-837069"></a>

## UAvaRundownMacroCollection::HasBindingFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownMacroCollection.cpp, строка 5 · function

```
bool UAvaRundownMacroCollection::HasBindingFor(const FInputChord & InInputChord) const
```

AST · строки 5–15

```
7 Перебор — for (const FAvaRundownMacroKeyBinding& KeyBinding : KeyBindings)
9   Если (KeyBinding.InputChord == InInputChord)
11     Возвращает true
14 Возвращает false
```

<a id="sym-837070"></a>

## UAvaRundownMacroCollection::ForEachBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownMacroCollection.cpp, строка 17 · function

```
int32 UAvaRundownMacroCollection::ForEachBinding(const FInputChord & InInputChord,TFunctionRef<bool (const FAvaRundownMacroKeyBinding &)> InCallback) const
```

AST · строки 17–31

```
19 Объявляет — int32 NumBindings = 0;
20 Перебор — for (const FAvaRundownMacroKeyBinding& KeyBinding : KeyBindings)
22   Если (KeyBinding.InputChord == InInputChord)
24     Если (InCallback(KeyBinding))
26       Операция — ++NumBindings
30 Возвращает NumBindings
```

<a id="sym-837071"></a>

## UAvaRundownMacroCollection::ForEachCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownMacroCollection.cpp, строка 33 · function

```
int32 UAvaRundownMacroCollection::ForEachCommand(const FInputChord & InInputChord,TFunctionRef<bool (const FAvaRundownMacroCommand &)> InCallback) const
```

AST · строки 33–50

```
35 Объявляет — int32 NumCommands = 0;
36 Перебор — for (const FAvaRundownMacroKeyBinding& KeyBinding : KeyBindings)
38   Если (KeyBinding.InputChord == InInputChord)
40     Перебор — for (const FAvaRundownMacroCommand& Command : KeyBinding.Commands)
42       Если (InCallback(Command))
44         Операция — ++NumCommands
49 Возвращает NumCommands
```

<a id="sym-837072"></a>

## UE::AvaMedia::RundownManagedInstance::Private::IsEditorTransacting

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 13 · function

```
bool UE::AvaMedia::RundownManagedInstance::Private::IsEditorTransacting()
```

AST · строки 13–20

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Возвращает GIsTransacting
17   Ветка препроцессора — #else
18     Возвращает false
```

<a id="sym-837073"></a>

## FAvaRundownManagedInstance::FAvaRundownManagedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 23 · function

```
FAvaRundownManagedInstance::FAvaRundownManagedInstance(FAvaRundownManagedInstanceCache * InParentCache,const FSoftObjectPath & InAssetPath)
```

AST · строки 23–27

```
24 Инициализирует — : ParentCache(InParentCache) , SourceAssetPath(InAssetPath) , ActivePageId(FAvaRundownPage::InvalidPageId)
27 Пустое тело функции.
```

<a id="sym-837074"></a>

## FAvaRundownManagedInstance::~FAvaRundownManagedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 29 · function

```
FAvaRundownManagedInstance::~FAvaRundownManagedInstance()
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-837075"></a>

## FAvaRundownManagedInstance::SetCurrentRundownPageForEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 32 · function

```
void FAvaRundownManagedInstance::SetCurrentRundownPageForEvents(UAvaRundown * InRundown,int32 InPageId)
```

AST · строки 32–36

```
34 Записывает в RundownForEvents значение InRundown
35 Записывает в ActivePageId значение InPageId
```

<a id="sym-837076"></a>

## FAvaRundownManagedInstance::InvalidateFromCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 38 · function

```
void FAvaRundownManagedInstance::InvalidateFromCache()
```

AST · строки 38–47

```
40 Если (ParentCache)
44   Вызывает ParentCache->InvalidateNoDelete(SourceAssetPath)
45   Записывает в ParentCache значение nullptr
```

<a id="sym-837077"></a>

## FAvaRundownManagedInstance::GetRemoteControlPresetInfoFromCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 49 · function

```
FAvaPlayableRemoteControlPresetInfo & FAvaRundownManagedInstance::GetRemoteControlPresetInfoFromCache(URemoteControlPreset * InRemoteControlPreset) const
```

Границы Ctags · строки 49–59

```
51 Записывает в RemoteControlPresetInfo значение IAvaPlayableRemoteControlPresetInfoCache::Get().GetRemoteControlPresetInfo(GetSourceAssetPath(), InRemoteControlPreset)
52 Если (RemoteControlPresetInfo.IsValid())
54   Возвращает *RemoteControlPresetInfo
57 Объявляет — static FAvaPlayableRemoteControlPresetInfo EmptyPresetInfo;
58 Возвращает EmptyPresetInfo
```

<a id="sym-837078"></a>

## FAvaRundownManagedInstance::RegisterSourceRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 61 · function

```
void FAvaRundownManagedInstance::RegisterSourceRemoteControlPresetDelegates(URemoteControlPreset * InSourceRemoteControlPreset)
```

AST · строки 61–84

```
63 Если (!::IsValid(InSourceRemoteControlPreset))
65   Завершает вызов без значения
68 Вызывает InSourceRemoteControlPreset->OnEntityExposed().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesExposed)
70 Вызывает InSourceRemoteControlPreset->OnEntityUnexposed().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUnexposed)
72 Вызывает InSourceRemoteControlPreset->OnEntitiesUpdated().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUpdated)
74 Вызывает InSourceRemoteControlPreset->OnExposedPropertiesModified().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlExposedPropertiesModified)
76 Вызывает InSourceRemoteControlPreset->OnControllerAdded().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlControllerAdded)
78 Вызывает InSourceRemoteControlPreset->OnControllerRemoved().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlControllerRemoved)
80 Вызывает InSourceRemoteControlPreset->OnControllerRenamed().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlControllerRenamed)
82 Вызывает InSourceRemoteControlPreset->OnControllerModified().AddRaw( this, &FAvaRundownManagedInstance::OnSourceRemoteControlControllerModified)
```

<a id="sym-837079"></a>

## FAvaRundownManagedInstance::UnregisterSourceRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 86 · function

```
void FAvaRundownManagedInstance::UnregisterSourceRemoteControlPresetDelegates(URemoteControlPreset * InSourceRemoteControlPreset) const
```

AST · строки 86–101

```
88 Если (!::IsValid(InSourceRemoteControlPreset))
90   Завершает вызов без значения
93 Вызывает InSourceRemoteControlPreset->OnEntityExposed().RemoveAll(this)
94 Вызывает InSourceRemoteControlPreset->OnEntityUnexposed().RemoveAll(this)
95 Вызывает InSourceRemoteControlPreset->OnEntitiesUpdated().RemoveAll(this)
96 Вызывает InSourceRemoteControlPreset->OnExposedPropertiesModified().RemoveAll(this)
97 Вызывает InSourceRemoteControlPreset->OnControllerAdded().RemoveAll(this)
98 Вызывает InSourceRemoteControlPreset->OnControllerRemoved().RemoveAll(this)
99 Вызывает InSourceRemoteControlPreset->OnControllerRenamed().RemoveAll(this)
100 Вызывает InSourceRemoteControlPreset->OnControllerModified().RemoveAll(this)
```

<a id="sym-837080"></a>

## FAvaRundownManagedInstance::RegisterManagedRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 103 · function

```
void FAvaRundownManagedInstance::RegisterManagedRemoteControlPresetDelegates(URemoteControlPreset * InManagedRemoteControlPreset)
```

AST · строки 103–110

```
105 Если (::IsValid(InManagedRemoteControlPreset))
107   Вызывает InManagedRemoteControlPreset->OnControllerModified().AddRaw(this, &FAvaRundownManagedInstance::OnManagedRemoteControlControllerModified)
```

<a id="sym-837081"></a>

## FAvaRundownManagedInstance::UnregisterManagedRemoteControlPresetDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 112 · function

```
void FAvaRundownManagedInstance::UnregisterManagedRemoteControlPresetDelegates(URemoteControlPreset * InManagedRemoteControlPreset) const
```

AST · строки 112–118

```
114 Если (::IsValid(InManagedRemoteControlPreset))
116   Вызывает InManagedRemoteControlPreset->OnControllerModified().RemoveAll(this)
```

<a id="sym-837082"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesExposed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 120 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesExposed(URemoteControlPreset * InSourcePreset,const FGuid & InEntityId)
```

Передаёт управление InvalidateFromCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает InvalidateFromCache()
```

<a id="sym-837083"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUnexposed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 125 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUnexposed(URemoteControlPreset * InSourcePreset,const FGuid & InEntityId)
```

Передаёт управление InvalidateFromCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает InvalidateFromCache()
```

<a id="sym-837084"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 130 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlEntitiesUpdated(URemoteControlPreset * InSourcePreset,const TSet<FGuid> & InModifiedEntities)
```

AST · строки 130–134

```
131 Пустое тело функции.
```

<a id="sym-837085"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlExposedPropertiesModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 136 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlExposedPropertiesModified(URemoteControlPreset * InSourcePreset,const TSet<FGuid> & InModifiedProperties)
```

AST · строки 136–163

```
145 Если (RemoteControlPresetInfo.IsValid())
147   Вызывает RemoteControlPresetInfo->Refresh(InSourcePreset)
149 Иначе
151   Вызывает GetRemoteControlPresetInfoFromCache(InSourcePreset)
154 Перебор — for (const FGuid& PropertyId : InModifiedProperties)
158   Если (DefaultRemoteControlValues.HasEntityValue(PropertyId))
160     Вызывает DefaultRemoteControlValues.SetEntityValue(PropertyId, InSourcePreset, true)
```

<a id="sym-837086"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 165 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerAdded(URemoteControlPreset * InSourcePreset,const FName NewControllerName,const FGuid & InControllerId)
```

Передаёт управление InvalidateFromCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает InvalidateFromCache()
```

<a id="sym-837087"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 170 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerRemoved(URemoteControlPreset * InSourcePreset,const FGuid & InControllerId)
```

Передаёт управление InvalidateFromCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает InvalidateFromCache()
```

<a id="sym-837088"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 175 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerRenamed(URemoteControlPreset * InSourcePreset,const FName InOldLabel,const FName InNewLabel)
```

Передаёт управление InvalidateFromCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает InvalidateFromCache()
```

<a id="sym-837089"></a>

## FAvaRundownManagedInstance::OnSourceRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 180 · function

```
void FAvaRundownManagedInstance::OnSourceRemoteControlControllerModified(URemoteControlPreset * InSourcePreset,const TSet<FGuid> & InModifiedControllerIds)
```

AST · строки 180–196

```
188 Перебор — for (const FGuid& ControllerId : InModifiedControllerIds)
191   Если (DefaultRemoteControlValues.HasControllerValue(ControllerId))
193     Вызывает DefaultRemoteControlValues.SetControllerValue(ControllerId, InSourcePreset, true)
```

<a id="sym-837090"></a>

## FAvaRundownManagedInstance::OnManagedRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstance.cpp, строка 198 · function

```
void FAvaRundownManagedInstance::OnManagedRemoteControlControllerModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds)
```

AST · строки 198–233

```
200 Объявляет — using namespace UE::AvaMedia::RundownManagedInstance::Private;
202 Если (!::IsValid(InPreset) || GetRemoteControlPreset() != InPreset || IsEditorTransacting())
204   Завершает вызов без значения
207 Объявляет — UAvaRundown* Rundown = RundownForEvents.Get();
209 Если (!Rundown || !Rundown->GetPage(ActivePageId).IsValidPage())
211   Завершает вызов без значения
214 Объявляет — TArray<FGuid, TInlineAllocator<1>> EventControllerIds;
216 Перебор — for (const FGuid& Id : InModifiedControllerIds)
218   Если (URCVirtualPropertyBase* Controller = InPreset->GetController(Id))
220     Если (FAvaPlayableRemoteControlValues::IsRuntimeEventController(Controller))
222       Вызывает EventControllerIds.Add(Id)
227 Если (!EventControllerIds.IsEmpty())
229   Объявляет — const bool bPushToProgram = UAvaMediaSettings::Get().bRundownPushControllerEventsToProgram;
230   Объявляет — const bool bPushToPreview = UAvaMediaSettings::Get().bRundownPushControllerEventsToPreview;
231   Вызывает Rundown->PushRuntimeRemoteControlEvents(EventControllerIds, ActivePageId, bPushToProgram, bPushToPreview)
```

<a id="sym-837091"></a>

## FAvaRundownManagedInstanceCache::FAvaRundownManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 15 · function

```
FAvaRundownManagedInstanceCache::FAvaRundownManagedInstanceCache()
```

AST · строки 15–27

```
17 Вызывает UPackage::PackageSavedWithContextEvent.AddRaw(this, &FAvaRundownManagedInstanceCache::OnPackageSaved)
18 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
20   Вызывает AssetRegistry->OnAssetRemoved().AddRaw(this, &FAvaRundownManagedInstanceCache::OnAssetRemoved)
22 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().AddRaw(this, &FAvaRundownManagedInstanceCache::OnAvaSyncPackageModified)
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает UAvaMediaSettings::GetMutable().OnSettingChanged().AddRaw(this, &FAvaRundownManagedInstanceCache::OnSettingChanged)
```

<a id="sym-837092"></a>

## FAvaRundownManagedInstanceCache::~FAvaRundownManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 29 · function

```
FAvaRundownManagedInstanceCache::~FAvaRundownManagedInstanceCache()
```

AST · строки 29–41

```
31 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
32 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
34   Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
36 Вызывает IAvaMediaModule::Get().GetOnAvaMediaSyncPackageModified().RemoveAll(this)
38 Ветка препроцессора — #if WITH_EDITOR
39   Вызывает UAvaMediaSettings::GetMutable().OnSettingChanged().RemoveAll(this)
```

<a id="sym-837093"></a>

## FAvaRundownManagedInstanceCache::GetOrLoadInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 43 · function

```
TSharedPtr<FAvaRundownManagedInstance> FAvaRundownManagedInstanceCache::GetOrLoadInstance(const FSoftObjectPath & InAssetPath)
```

AST · строки 43–78

```
45 Вызывает FinishPendingActions()
47 Если (InAssetPath.IsNull())
49   Возвращает nullptr
52 Вызывает OrderQueue.Remove(InAssetPath)
53 Вызывает OrderQueue.Add(InAssetPath)
55 Если (const TSharedPtr<FAvaRundownManagedInstance>* ExistingEntry = Instances.Find(InAssetPath))
57   Если (ExistingEntry->IsValid())
59     Возвращает *ExistingEntry
63 Объявляет — TSharedPtr<FAvaRundownManagedInstance> NewEntry;
65 Объявляет — const FString PackageName = InAssetPath.GetLongPackageName();
66 Если (FAvaPlaybackUtils::IsMapAsset(PackageName))
68   Записывает в NewEntry значение MakeShared<FAvaRundownManagedInstanceLevel>(this, InAssetPath)
71 Если (NewEntry.IsValid() && NewEntry->IsValid())
73   Вызывает Instances.Add(InAssetPath, NewEntry)
74   Вызывает TrimCache()
77 Возвращает NewEntry
```

<a id="sym-837094"></a>

## FAvaRundownManagedInstanceCache::InvalidateNoDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 80 · function

```
void FAvaRundownManagedInstanceCache::InvalidateNoDelete(const FSoftObjectPath & InAssetPath)
```

AST · строки 80–87

```
82 Если (Instances.Contains(InAssetPath) && !PendingInvalidatedPaths.Contains(InAssetPath))
84   Вызывает PendingInvalidatedPaths.Add(InAssetPath)
85   Вызывает OnEntryInvalidated.Broadcast(InAssetPath)
```

<a id="sym-837095"></a>

## FAvaRundownManagedInstanceCache::Invalidate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 89 · function

```
void FAvaRundownManagedInstanceCache::Invalidate(const FSoftObjectPath & InAssetPath)
```

AST · строки 89–100

```
93 Вызывает FinishPendingActions()
95 Если (Instances.Contains(InAssetPath))
97   Вызывает RemoveEntry(InAssetPath)
98   Вызывает OnEntryInvalidated.Broadcast(InAssetPath)
```

<a id="sym-837096"></a>

## FAvaRundownManagedInstanceCache::GetMaximumCacheSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 102 · function

```
int32 FAvaRundownManagedInstanceCache::GetMaximumCacheSize() const
```

AST · строки 102–105

```
104 Возвращает UAvaMediaSettings::Get().ManagedInstanceCacheMaximumSize
```

<a id="sym-837097"></a>

## FAvaRundownManagedInstanceCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 107 · function

```
void FAvaRundownManagedInstanceCache::Flush(const FSoftObjectPath & InAssetPath)
```

AST · строки 107–116

```
109 Если (const TSharedPtr<FAvaRundownManagedInstance>* ExistingEntry = Instances.Find(InAssetPath))
111   Если (ExistingEntry->GetSharedReferenceCount() <= 1)
113     Вызывает RemoveEntry(InAssetPath)
```

<a id="sym-837098"></a>

## FAvaRundownManagedInstanceCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 118 · function

```
void FAvaRundownManagedInstanceCache::Flush()
```

AST · строки 118–142

```
120 Вызывает RemoveEntries([](const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaRundownManagedInstance>& InManagedInstance) { return (InManagedInstance.GetSharedReferenceCount() <= 1) ? true : false; }, false)
127 Если (UE_LOG_ACTIVE(LogAvaRundown, Verbose))
129   Если (Instances.Num() > 0)
131     Вызывает UE_LOGF(LogAvaRundown, Verbose, "Managed Instance Cache: Assets remaining in cache after flush:")
132     Перебор — for (TPair<FSoftObjectPath, TSharedPtr<FAvaRundownManagedInstance>>& Entry : Instances)
134       Вызывает UE_LOGF(LogAvaRundown, Verbose, "- Asset: \"%ls\" RefCount: %d", *Entry.Key.ToString(), Entry.Value.GetSharedReferenceCount())
137   Иначе
139     Вызывает UE_LOGF(LogAvaRundown, Verbose, "Managed Instance Cache: No Assets remaining in cache after flush.")
```

<a id="sym-837099"></a>

## FAvaRundownManagedInstanceCache::Flush::__anona666faa90102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 121 · function

```
FAvaRundownManagedInstanceCache::Flush::__anona666faa90102(const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaRundownManagedInstance>& InManagedInstance)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Возвращает (InManagedInstance.GetSharedReferenceCount() <= 1) ? true : false
```

<a id="sym-837100"></a>

## FAvaRundownManagedInstanceCache::TrimCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 144 · function

```
void FAvaRundownManagedInstanceCache::TrimCache()
```

AST · строки 144–156

```
146 Объявляет — const int32 MaximumCacheSize = GetMaximumCacheSize();
147 Если (MaximumCacheSize > 0)
149   Цикл с условием — while (OrderQueue.Num() > MaximumCacheSize)
152     Вызывает Instances.Remove(OrderQueue[0])
153     Вызывает OrderQueue.RemoveAt(0)
```

<a id="sym-837101"></a>

## FAvaRundownManagedInstanceCache::FinishPendingActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 158 · function

```
void FAvaRundownManagedInstanceCache::FinishPendingActions()
```

Передаёт управление RemovePendingInvalidatedPaths без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает RemovePendingInvalidatedPaths()
```

<a id="sym-837102"></a>

## FAvaRundownManagedInstanceCache::GetManagedInstancesForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 163 · function

```
TArray<TSharedPtr<FAvaRundownManagedInstance>> FAvaRundownManagedInstanceCache::GetManagedInstancesForPage(const UAvaRundown * InRundown,const FAvaRundownPage & InPage)
```

AST · строки 163–179

```
165 Объявляет — const TArray<FSoftObjectPath> AssetPaths = InPage.GetAssetPaths(InRundown);
167 Объявляет — TArray<TSharedPtr<FAvaRundownManagedInstance>> OutInstances;
168 Вызывает OutInstances.Reserve(AssetPaths.Num())
170 Перебор — for (const FSoftObjectPath& AssetPath : AssetPaths)
172   Если (TSharedPtr<FAvaRundownManagedInstance> Instance = GetOrLoadInstance(AssetPath))
174     Вызывает OutInstances.Add(Instance)
178 Возвращает OutInstances
```

<a id="sym-837103"></a>

## FAvaRundownManagedInstanceCache::GetManagedHandlesForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 181 · function

```
FAvaRundownManagedInstanceHandles FAvaRundownManagedInstanceCache::GetManagedHandlesForPage(UAvaRundown * InRundown,const FAvaRundownPage & InPage)
```

AST · строки 181–184

```
183 Возвращает FAvaRundownManagedInstanceHandles(GetManagedInstancesForPage(InRundown, InPage), InRundown, InPage.GetPageId())
```

<a id="sym-837104"></a>

## FAvaRundownManagedInstanceCache::RemovePendingInvalidatedPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 186 · function

```
void FAvaRundownManagedInstanceCache::RemovePendingInvalidatedPaths()
```

AST · строки 186–193

```
188 Перебор — for (const FSoftObjectPath& InvalidatedPath : PendingInvalidatedPaths)
190   Вызывает RemoveEntry(InvalidatedPath)
192 Вызывает PendingInvalidatedPaths.Reset()
```

<a id="sym-837105"></a>

## FAvaRundownManagedInstanceCache::RemoveEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 195 · function

```
void FAvaRundownManagedInstanceCache::RemoveEntry(const FSoftObjectPath & InAssetPath)
```

AST · строки 195–199

```
197 Вызывает OrderQueue.Remove(InAssetPath)
198 Вызывает Instances.Remove(InAssetPath)
```

<a id="sym-837106"></a>

## FAvaRundownManagedInstanceCache::RemoveEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 201 · function

```
void FAvaRundownManagedInstanceCache::RemoveEntries(TFunctionRef<bool (const FSoftObjectPath &,const TSharedPtr<FAvaRundownManagedInstance> &)> InRemovePredicate,bool bInNotify)
```

AST · строки 201–224

```
203 Объявляет — TArray<FSoftObjectPath> AssetsToNotify;
205 Цикл — for (TMap<FSoftObjectPath, TSharedPtr<FAvaRundownManagedInstance>>::TIterator EntryIt = Instances.CreateIterator(); EntryIt; ++EntryIt)
207   Если (InRemovePredicate(EntryIt.Key(), EntryIt.Value()))
209     Если (bInNotify)
211       Вызывает AssetsToNotify.Add(EntryIt.Key())
213     Вызывает OrderQueue.Remove(EntryIt.Key())
214     Вызывает EntryIt.RemoveCurrent()
220 Перебор — for (const FSoftObjectPath& AssetPath : AssetsToNotify)
222   Вызывает OnEntryInvalidated.Broadcast(AssetPath)
```

<a id="sym-837107"></a>

## FAvaRundownManagedInstanceCache::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 226 · function

```
void FAvaRundownManagedInstanceCache::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

AST · строки 226–234

```
228 Если (InObjectSaveContext.IsProceduralSave())
230   Завершает вызов без значения
233 Вызывает OnPackageModified(InPackage->GetFName())
```

<a id="sym-837108"></a>

## FAvaRundownManagedInstanceCache::OnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 236 · function

```
void FAvaRundownManagedInstanceCache::OnAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

AST · строки 236–243

```
238 Вызывает UE_LOGF(LogAvaMedia, Verbose, "A sync operation has touched the package \"%ls\" on disk. Managed Motion Design Instance Cache notified.", *InPackageName.ToString())
242 Вызывает OnPackageModified(InPackageName)
```

<a id="sym-837109"></a>

## FAvaRundownManagedInstanceCache::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 245 · function

```
void FAvaRundownManagedInstanceCache::OnAssetRemoved(const FAssetData & InAssetData)
```

Передаёт управление OnPackageModified с аргументами InAssetData.PackageName. Сам вызов записан как отдельная инструкция.

AST · строки 245–249

```
248 Вызывает OnPackageModified(InAssetData.PackageName)
```

<a id="sym-837110"></a>

## FAvaRundownManagedInstanceCache::OnPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 251 · function

```
void FAvaRundownManagedInstanceCache::OnPackageModified(const FName & InPackageName)
```

AST · строки 251–265

```
254 Вызывает RemoveEntries([InPackageName](const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaRundownManagedInstance>&) { if (InAssetPath.GetLongPackageFName() == InPackageName) { UE_LOGF(LogAvaMedia, Log, "Managed Motion Design Instance Cache: Package \"%ls\" being touched caused asset \"%ls\" to be invalidated.", *InPackageName.ToString(), *InAssetPath.ToString()); return true; } return false; }, true)
```

<a id="sym-837111"></a>

## FAvaRundownManagedInstanceCache::OnPackageModified::__anona666faa90202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 255 · function

```
FAvaRundownManagedInstanceCache::OnPackageModified::__anona666faa90202(const FSoftObjectPath& InAssetPath, const TSharedPtr<FAvaRundownManagedInstance>&)
```

Лямбда AST · строки 255–264

```
254 Захват лямбды — [InPackageName]
256 Если (InAssetPath.GetLongPackageFName() == InPackageName)
258   Вызывает UE_LOGF(LogAvaMedia, Log, "Managed Motion Design Instance Cache: Package \"%ls\" being touched caused asset \"%ls\" to be invalidated.", *InPackageName.ToString(), *InAssetPath.ToString())
261   Возвращает true
263 Возвращает false
```

<a id="sym-837112"></a>

## FAvaRundownManagedInstanceCache::OnSettingChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceCache.cpp, строка 267 · function

```
void FAvaRundownManagedInstanceCache::OnSettingChanged(UObject *,struct FPropertyChangedEvent &)
```

Передаёт управление TrimCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает TrimCache()
```

<a id="sym-837113"></a>

## UE::AvaMedia::Rundown::Private::UnregisterRundownForEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceHandle.cpp, строка 11 · function

```
void UE::AvaMedia::Rundown::Private::UnregisterRundownForEvents(const TSharedPtr<FAvaRundownManagedInstance> & InInstance,const UAvaRundown * InRundown,int32 InPageId)
```

AST · строки 11–20

```
13 Если (InInstance && InInstance->GetRundownForEvents() == InRundown && InInstance->GetActivePageIdForEvents() == InPageId)
15   Вызывает UE_LOGF(LogAvaRundown, Verbose, "Unregister Managed Instance %ls page id %d from RC Events routing.", *InInstance->GetSourceAssetPath().ToString(), InPageId)
18   Вызывает InInstance->SetCurrentRundownPageForEvents(nullptr, InvalidPageId)
```

<a id="sym-837114"></a>

## UE::AvaMedia::Rundown::Private::UnregisterRundownForEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceHandle.cpp, строка 23 · function

```
void UE::AvaMedia::Rundown::Private::UnregisterRundownForEvents(TConstArrayView<TSharedPtr<FAvaRundownManagedInstance>> InInstances,const UAvaRundown * InRundown,int32 InPageId)
```

AST · строки 23–29

```
25 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& Instance : InInstances)
27   Вызывает UnregisterRundownForEvents(Instance, InRundown, InPageId)
```

<a id="sym-837115"></a>

## FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceHandle.cpp, строка 32 · function

```
FAvaRundownManagedInstanceHandles::FAvaRundownManagedInstanceHandles(const TArray<TSharedPtr<FAvaRundownManagedInstance>> & InInstances,UAvaRundown * InRundown,int32 InPageId)
```

AST · строки 32–42

```
33 Инициализирует — : Instances(InInstances) , RegisteredRundown(InRundown) , RegisteredPageId(InPageId)
37 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& Instance : Instances)
40   Вызывает Instance->SetCurrentRundownPageForEvents(InRundown, InPageId)
```

<a id="sym-837116"></a>

## FAvaRundownManagedInstanceHandles::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceHandle.cpp, строка 44 · function

```
void FAvaRundownManagedInstanceHandles::Reset()
```

AST · строки 44–48

```
46 Вызывает UE::AvaMedia::Rundown::Private::UnregisterRundownForEvents(Instances, RegisteredRundown.Get(), RegisteredPageId)
47 Вызывает Instances.Reset()
```

<a id="sym-837117"></a>

## FAvaRundownManagedInstanceHandles::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceHandle.cpp, строка 50 · function

```
FAvaRundownManagedInstanceHandles & FAvaRundownManagedInstanceHandles::operator =(FAvaRundownManagedInstanceHandles && InOther)
```

Границы Ctags · строки 50–82

```
52 Если (&InOther == this)
54   Возвращает *this
59 Перебор — for (TSharedPtr<FAvaRundownManagedInstance>& Instance : Instances)
61   Если (Instance)
63     Если (InOther.Instances.Contains(Instance))
65       Вызывает Instance.Reset()
67     Иначе
70       Вызывает UE::AvaMedia::Rundown::Private::UnregisterRundownForEvents(Instance, RegisteredRundown.Get(), RegisteredPageId)
77 Вызывает Swap(RegisteredRundown,InOther.RegisteredRundown)
78 Вызывает Swap(RegisteredPageId, InOther.RegisteredPageId)
80 Записывает в Instances значение MoveTemp(InOther.Instances)
81 Возвращает *this
```

<a id="sym-837118"></a>

## UE::AvaRundownManagedInstanceLevel::Private::LoadLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 19 · function

```
UWorld * UE::AvaRundownManagedInstanceLevel::Private::LoadLevel(const FSoftObjectPath & InAssetPath)
```

AST · строки 19–22

```
21 Возвращает Cast<UWorld>(InAssetPath.TryLoad())
```

<a id="sym-837119"></a>

## UE::AvaRundownManagedInstanceLevel::Private::LoadLevelInstanceInPackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 25 · function

```
UWorld * UE::AvaRundownManagedInstanceLevel::Private::LoadLevelInstanceInPackage(const FSoftObjectPath & InSourceAssetPath,UPackage * InDestinationPackage)
```

AST · строки 25–69

```
27 Если (!InDestinationPackage)
29   Возвращает nullptr
32 Объявляет — const FPackagePath SourcePackagePath = FPackagePath::FromPackageNameUnchecked(InSourceAssetPath.GetLongPackageFName());
33 Объявляет — constexpr EPackageFlags PackageFlags = PKG_ContainsMap;
34 Объявляет — const FLinkerInstancingContext* InstancingContextPtr = nullptr;
35 Объявляет — const FName ManagedPackageName = InDestinationPackage->GetFName();
36 Ветка препроцессора — #if WITH_EDITOR
37   Объявляет — FLinkerInstancingContext InstancingContext;
41   Объявляет — const FString ExternalActorsPathStr = ULevel::GetExternalActorsPath(SourcePackagePath.GetPackageName());
42   Объявляет — const FString DesiredPackageNameStr = ManagedPackageName.ToString();
44   Вызывает InstancingContext.AddPackageMappingFunc([ExternalActorsPathStr, DesiredPackageNameStr](FName Original) { const FString OriginalStr = Original.ToString(); if (OriginalStr.StartsWith(ExternalActorsPathStr)) { return FName(*ULevel::GetExternalActorPackageInstanceName(DesiredPackageNameStr, OriginalStr)); } return Original; })
54   Записывает в InstancingContextPtr значение &InstancingContext
58 Объявляет — constexpr int32 LoadPriority = MAX_int32;
60 Объявляет — const int32 LocalRequestId = LoadPackageAsync(SourcePackagePath, ManagedPackageName, FLoadPackageAsyncDelegate(), PackageFlags, INDEX_NONE, LoadPriority, InstancingContextPtr);
63 Вызывает FlushAsyncLoading(LocalRequestId)
66 Вызывает FAvaPlaybackUtils::FlushPackageLoading(InDestinationPackage)
68 Возвращает UWorld::FindWorldInPackage(InDestinationPackage)
```

<a id="sym-837120"></a>

## UE::AvaRundownManagedInstanceLevel::Private::LoadLevelInstanceInPackage::__anon1fdffb2d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 45 · function

```
UE::AvaRundownManagedInstanceLevel::Private::LoadLevelInstanceInPackage::__anon1fdffb2d0102(FName Original)
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — [ExternalActorsPathStr, DesiredPackageNameStr]
46 Объявляет — const FString OriginalStr = Original.ToString();
47 Если (OriginalStr.StartsWith(ExternalActorsPathStr))
49   Возвращает FName(*ULevel::GetExternalActorPackageInstanceName(DesiredPackageNameStr, OriginalStr))
51 Возвращает Original
```

<a id="sym-837121"></a>

## UE::AvaRundownManagedInstanceLevel::Private::FindRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 71 · function

```
URemoteControlPreset * UE::AvaRundownManagedInstanceLevel::Private::FindRemoteControlPreset(ULevel * InLevel)
```

AST · строки 71–75

```
73 Объявляет — const AAvaScene* AvaScene = AAvaScene::GetScene(InLevel, false);
74 Возвращает AvaScene ? AvaScene->GetRemoteControlPreset() : nullptr
```

<a id="sym-837122"></a>

## FAvaRundownManagedInstanceLevel::FAvaRundownManagedInstanceLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 78 · function

```
FAvaRundownManagedInstanceLevel::FAvaRundownManagedInstanceLevel(FAvaRundownManagedInstanceCache * InParentCache,const FSoftObjectPath & InAssetPath)
```

AST · строки 78–121

```
79 Инициализирует — : FAvaRundownManagedInstance(InParentCache, InAssetPath)
81 Объявляет — using namespace UE::AvaRundownManagedInstanceLevel::Private;
84 Если (UWorld* SourceLevel = Cast<UWorld>(InAssetPath.ResolveObject()))
87   Записывает в SourceLevelWeak значение SourceLevel
89   Вызывает RegisterSourceRemoteControlPresetDelegates(FindRemoteControlPreset(SourceLevel->PersistentLevel))
92 Записывает в ManagedLevelPackage значение FAvaRundownManagedInstanceUtils::MakeManagedInstancePackage(InAssetPath)
93 Если (!ManagedLevelPackage)
95   Вызывает UE_LOGF(LogAvaMedia, Error, "Unable to create a Managed Motion Design Level Package for %ls", *InAssetPath.ToString())
96   Завершает вызов без значения
100 Записывает в ManagedLevel значение LoadLevelInstanceInPackage(InAssetPath, ManagedLevelPackage)
102 Если (!ManagedLevel)
104   Вызывает UE_LOGF(LogAvaMedia, Error, "Unable to duplicate Source Motion Design Level: %ls", *InAssetPath.ToString())
105   Завершает вызов без значения
108 Вызывает ManagedLevel->SetFlags(RF_Public | RF_Transient)
110 Записывает в ManagedRemoteControlPreset значение FindRemoteControlPreset(ManagedLevel->PersistentLevel)
111 Вызывает FAvaRemoteControlRebind::RebindUnboundEntities(ManagedRemoteControlPreset, ManagedLevel->PersistentLevel)
112 Вызывает RegisterManagedRemoteControlPresetDelegates(ManagedRemoteControlPreset)
115 Объявляет — constexpr bool bIsDefault = true;
116 Вызывает DefaultRemoteControlValues.CopyFrom(ManagedRemoteControlPreset, bIsDefault)
118 Вызывает FAvaRundownManagedInstanceUtils::PreventWorldFromBeingSeenAsLeakingByLevelEditor(ManagedLevel.Get())
120 Вызывает IAvaMediaModule::Get().GetOnMapChangedEvent().AddRaw(this, &FAvaRundownManagedInstanceLevel::OnMapChangedEvent)
```

<a id="sym-837123"></a>

## FAvaRundownManagedInstanceLevel::~FAvaRundownManagedInstanceLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 123 · function

```
FAvaRundownManagedInstanceLevel::~FAvaRundownManagedInstanceLevel()
```

AST · строки 123–142

```
125 Вызывает IAvaMediaModule::Get().GetOnMapChangedEvent().RemoveAll(this)
127 Если (ManagedRemoteControlPreset)
129   Вызывает FAvaRemoteControlUtils::UnregisterRemoteControlPreset(ManagedRemoteControlPreset)
130   Вызывает UnregisterManagedRemoteControlPresetDelegates(ManagedRemoteControlPreset)
133 Если (ManagedLevelPackage)
135   Вызывает ManagedLevelPackage->ClearDirtyFlag()
138 Записывает в ManagedLevel значение nullptr
139 Записывает в ManagedLevelPackage значение nullptr
140 Записывает в ManagedRemoteControlPreset значение nullptr
141 Вызывает DiscardSourceLevel()
```

<a id="sym-837124"></a>

## FAvaRundownManagedInstanceLevel::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 144 · function

```
void FAvaRundownManagedInstanceLevel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 144–149

```
146 Вызывает Collector.AddReferencedObject( ManagedLevel )
147 Вызывает Collector.AddReferencedObject( ManagedLevelPackage )
148 Вызывает Collector.AddReferencedObject( ManagedRemoteControlPreset )
```

<a id="sym-837125"></a>

## FAvaRundownManagedInstanceLevel::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 151 · function

```
FString FAvaRundownManagedInstanceLevel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAvaRundownManagedInstanceLevel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает TEXT("FAvaRundownManagedInstanceLevel")
```

<a id="sym-837126"></a>

## FAvaRundownManagedInstanceLevel::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 156 · function

```
IAvaSceneInterface * FAvaRundownManagedInstanceLevel::GetSceneInterface() const
```

AST · строки 156–159

```
158 Возвращает ManagedLevel ? static_cast<IAvaSceneInterface*>(AAvaScene::GetScene(ManagedLevel->PersistentLevel, false)) : nullptr
```

<a id="sym-837127"></a>

## FAvaRundownManagedInstanceLevel::DiscardSourceLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 161 · function

```
void FAvaRundownManagedInstanceLevel::DiscardSourceLevel()
```

AST · строки 161–169

```
163 Если (const UWorld* SourceLevel = SourceLevelWeak.Get())
165   Объявляет — using namespace UE::AvaRundownManagedInstanceLevel::Private;
166   Вызывает UnregisterSourceRemoteControlPresetDelegates(FindRemoteControlPreset(SourceLevel->PersistentLevel))
168 Вызывает SourceLevelWeak.Reset()
```

<a id="sym-837128"></a>

## FAvaRundownManagedInstanceLevel::OnMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.cpp, строка 171 · function

```
void FAvaRundownManagedInstanceLevel::OnMapChangedEvent(UWorld * InWorld,EAvaMediaMapChangeType InEventType)
```

AST · строки 171–197

```
173 Если (!InWorld->GetPackage())
175   Завершает вызов без значения
178 Если (SourceAssetPath.GetLongPackageFName() != InWorld->GetPackage()->GetFName())
180   Завершает вызов без значения
183 Если (InEventType == EAvaMediaMapChangeType::LoadMap)
185   Объявляет — using namespace UE::AvaRundownManagedInstanceLevel::Private;
187   Если (UWorld* SourceLevel = LoadLevel(SourceAssetPath))
189     Записывает в SourceLevelWeak значение SourceLevel
190     Вызывает RegisterSourceRemoteControlPresetDelegates(FindRemoteControlPreset(SourceLevel->PersistentLevel))
193 Иначе
193   Если (InEventType == EAvaMediaMapChangeType::TearDownWorld)
195     Вызывает DiscardSourceLevel()
```

<a id="sym-837129"></a>

## FAvaRundownManagedInstanceLevel::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 15 · prototype

```
FAvaRundownManagedInstanceLevel::UE_AVA_INHERITS(FAvaRundownManagedInstanceLevel,FAvaRundownManagedInstance)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-837130"></a>

## FAvaRundownManagedInstanceLevel::FAvaRundownManagedInstanceLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 17 · prototype

```
FAvaRundownManagedInstanceLevel::FAvaRundownManagedInstanceLevel(FAvaRundownManagedInstanceCache * InParentCache,const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837122)

<a id="sym-837131"></a>

## FAvaRundownManagedInstanceLevel::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 21 · prototype

```
void FAvaRundownManagedInstanceLevel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0838.md#sym-837124)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-837132"></a>

## FAvaRundownManagedInstanceLevel::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 22 · prototype

```
FString FAvaRundownManagedInstanceLevel::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837125)

<a id="sym-837133"></a>

## FAvaRundownManagedInstanceLevel::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 26 · function

```
bool FAvaRundownManagedInstanceLevel::IsValid() const
```

Результат определяет оператор != для левого операнда ManagedLevel и правого операнда nullptr.

AST · строки 26–26

```
26 Возвращает ManagedLevel != nullptr
```

<a id="sym-837134"></a>

## FAvaRundownManagedInstanceLevel::GetRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 27 · function

```
URemoteControlPreset * FAvaRundownManagedInstanceLevel::GetRemoteControlPreset() const
```

AST · строки 27–27

```
27 Возвращает ManagedRemoteControlPreset
```

<a id="sym-837135"></a>

## FAvaRundownManagedInstanceLevel::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 28 · prototype

```
IAvaSceneInterface * FAvaRundownManagedInstanceLevel::GetSceneInterface() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837126)

<a id="sym-837136"></a>

## FAvaRundownManagedInstanceLevel::DiscardSourceLevel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 32 · prototype

```
void FAvaRundownManagedInstanceLevel::DiscardSourceLevel()
```

[Разбор связанной реализации](symbols-0838.md#sym-837127)

<a id="sym-837137"></a>

## FAvaRundownManagedInstanceLevel::OnMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceLevel.h, строка 33 · prototype

```
void FAvaRundownManagedInstanceLevel::OnMapChangedEvent(UWorld * InWorld,EAvaMediaMapChangeType InEventType)
```

[Разбор связанной реализации](symbols-0838.md#sym-837128)

<a id="sym-837138"></a>

## FAvaRundownManagedInstanceUtils::MakeManagedInstancePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceUtils.cpp, строка 10 · function

```
UPackage * FAvaRundownManagedInstanceUtils::MakeManagedInstancePackage(const FSoftObjectPath & InAssetPath)
```

AST · строки 10–53

```
16 Объявляет — FString InstancePackageName = TEXT("/Temp/Managed");
19 Объявляет — FString InstanceSubPath;
20 Если (!InAssetPath.GetLongPackageName().Split(TEXT("/Game"), nullptr, &InstanceSubPath))
22   Записывает в InstanceSubPath значение InAssetPath.GetLongPackageName()
24 Обновляет InstancePackageName операцией += с InstanceSubPath
26 Объявляет — UPackage* ManagedInstancePackage = nullptr;
29 Если (FindObject<UPackage>( nullptr, *InstancePackageName))
31   Объявляет — FString UniqueInstancePackageName = MakeUniqueObjectName( nullptr, UPackage::StaticClass(), FName(*InstancePackageName)).ToString();
33   Вызывает UE_LOGF(LogAvaMedia, Warning, "Package \"%ls\" for Motion Design Managed Instance already exists. Will use \"%ls\" instead.", *InstancePackageName, *UniqueInstancePackageName)
37   Записывает в InstancePackageName значение UniqueInstancePackageName
40 Записывает в ManagedInstancePackage значение CreatePackage(*InstancePackageName)
41 Если (ManagedInstancePackage)
43   Вызывает ManagedInstancePackage->SetFlags(RF_Transient | RF_Public)
45 Иначе
48   Вызывает UE_LOGF(LogAvaMedia, Error, "Unable to create package \"%ls\" for Motion Design Managed Instance.", *InstancePackageName)
52 Возвращает ManagedInstancePackage
```

<a id="sym-837139"></a>

## FAvaRundownManagedInstanceUtils::PreventWorldFromBeingSeenAsLeakingByLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceUtils.cpp, строка 55 · function

```
void FAvaRundownManagedInstanceUtils::PreventWorldFromBeingSeenAsLeakingByLevelEditor(UWorld * InWorld)
```

AST · строки 55–74

```
59 Записывает в InWorld->WorldType значение EWorldType::Inactive
61 Если (UPackage* Package = InWorld->GetPackage())
64   Вызывает Package->SetFlags(RF_Transient)
66   Ветка препроцессора — #if WITH_EDITOR
68     Вызывает Package->MarkAsNewlyCreated()
72   Вызывает Package->ClearDirtyFlag()
```

<a id="sym-837140"></a>

## FAvaRundownManagedInstanceUtils::MakeManagedInstancePackage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceUtils.h, строка 15 · prototype

```
UPackage * FAvaRundownManagedInstanceUtils::MakeManagedInstancePackage(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837138)

<a id="sym-837141"></a>

## FAvaRundownManagedInstanceUtils::PreventWorldFromBeingSeenAsLeakingByLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownManagedInstanceUtils.h, строка 16 · prototype

```
void FAvaRundownManagedInstanceUtils::PreventWorldFromBeingSeenAsLeakingByLevelEditor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0838.md#sym-837139)

<a id="sym-837142"></a>

## FAvaRundownPage::FAvaRundownPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 29 · function

```
FAvaRundownPage::FAvaRundownPage(int32 InPageId,int32 InTemplateId)
```

AST · строки 29–34

```
30 Инициализирует — : PageId(InPageId) , TemplateId(InTemplateId) , PageName(TEXT("New Page"))
33 Пустое тело функции.
```

<a id="sym-837143"></a>

## FAvaRundownPage::IsValidPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 36 · function

```
bool FAvaRundownPage::IsValidPage() const
```

AST · строки 36–40

```
38 Возвращает this != &FAvaRundownPage::NullPage && PageId != InvalidPageId
```

<a id="sym-837144"></a>

## FAvaRundownPage::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 42 · function

```
void FAvaRundownPage::Rename(const FString & InNewName)
```

Выполняет присваивание PageName из InNewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в PageName значение InNewName
```

<a id="sym-837145"></a>

## FAvaRundownPage::RenameFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 47 · function

```
void FAvaRundownPage::RenameFriendlyName(const FString & InNewName)
```

AST · строки 47–50

```
49 Записывает в FriendlyName значение FText::FromString(InNewName)
```

<a id="sym-837146"></a>

## UE::AvaRundownPage::Private::GetPageStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 55 · function

```
FAvaRundownChannelPageStatus UE::AvaRundownPage::Private::GetPageStatus(EAvaBroadcastChannelType InType,EAvaPlaybackStatus InPlaybackStatus,bool bInPagePlaying,bool bInAssetNeedSync)
```

AST · строки 55–83

```
57 Выбор ветви — switch (InPlaybackStatus)
59   Ветка EAvaPlaybackStatus::Unknown
60     Возвращает {InType,!bInAssetNeedSync ? EAvaRundownPageStatus::Unknown : EAvaRundownPageStatus::NeedsSync, bInAssetNeedSync}
61   Ветка EAvaPlaybackStatus::Missing
62     Возвращает {InType, EAvaRundownPageStatus::Missing, false}
63   Ветка EAvaPlaybackStatus::Syncing
64     Возвращает {InType, EAvaRundownPageStatus::Syncing, false}
65   Ветка EAvaPlaybackStatus::Available
67     Возвращает {InType, !bInAssetNeedSync ? EAvaRundownPageStatus::Available : EAvaRundownPageStatus::NeedsSync, bInAssetNeedSync}
68   Ветка EAvaPlaybackStatus::Loading
69     Возвращает {InType, EAvaRundownPageStatus::Loading, bInAssetNeedSync}
70   Ветка EAvaPlaybackStatus::Loaded
71     Возвращает {InType, EAvaRundownPageStatus::Loaded, bInAssetNeedSync}
72   Ветка EAvaPlaybackStatus::Starting
73     Возвращает {InType, EAvaRundownPageStatus::Loading, bInAssetNeedSync}
74   Ветка EAvaPlaybackStatus::Started
75     Возвращает {InType, bInPagePlaying ? EAvaRundownPageStatus::Playing : EAvaRundownPageStatus::Loaded, bInAssetNeedSync}
76   Ветка EAvaPlaybackStatus::Stopping
77   Ветка EAvaPlaybackStatus::Unloading
78     Возвращает {InType, EAvaRundownPageStatus::Available, bInAssetNeedSync}
79   Ветка EAvaPlaybackStatus::Error
80   Ветка default
81     Возвращает {InType, EAvaRundownPageStatus::Error, bInAssetNeedSync}
```

<a id="sym-837147"></a>

## UE::AvaRundownPage::Private::GetProgramPageStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 85 · function

```
FAvaRundownChannelPageStatus UE::AvaRundownPage::Private::GetProgramPageStatus(EAvaPlaybackStatus InPlaybackStatus,bool bInPagePlaying,bool bInAssetNeedSync)
```

Возвращает результат GetPageStatus с аргументами EAvaBroadcastChannelType::Program, InPlaybackStatus, bInPagePlaying, bInAssetNeedSync. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GetPageStatus(EAvaBroadcastChannelType::Program, InPlaybackStatus, bInPagePlaying, bInAssetNeedSync)
```

<a id="sym-837148"></a>

## UE::AvaRundownPage::Private::GetPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 90 · function

```
EAvaPlaybackStatus UE::AvaRundownPage::Private::GetPlaybackStatus(EAvaPlaybackAssetStatus InAssetStatus)
```

AST · строки 90–105

```
92 Выбор ветви — switch (InAssetStatus)
94   Ветка EAvaPlaybackAssetStatus::Unknown
95     Возвращает EAvaPlaybackStatus::Unknown
96   Ветка EAvaPlaybackAssetStatus::Missing
97     Возвращает EAvaPlaybackStatus::Missing
98   Ветка EAvaPlaybackAssetStatus::MissingDependencies
99   Ветка EAvaPlaybackAssetStatus::NeedsSync
100   Ветка EAvaPlaybackAssetStatus::Available
101     Возвращает EAvaPlaybackStatus::Available
102   Ветка default
103     Возвращает EAvaPlaybackStatus::Unknown
```

<a id="sym-837149"></a>

## FAvaRundownPage::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 109 · function

```
FText FAvaRundownPage::GetPageDescription() const
```

AST · строки 109–122

```
111 Если (HasPageFriendlyName())
113   Возвращает FriendlyName
116 Если (HasPageSummary())
118   Возвращает PageSummary
121 Возвращает FText::FromString(PageName)
```

<a id="sym-837150"></a>

## FAvaRundownPage::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 124 · function

```
bool FAvaRundownPage::UpdatePageSummary(const UAvaRundown * InRundown)
```

AST · строки 124–150

```
126 Объявляет — const bool bShouldUpdateDescription = !HasPageSummary();
127 Если (!IsValidPage() || IsTemplate() || !bShouldUpdateDescription)
129   Возвращает false
132 Объявляет — const TArray<FSoftObjectPath> AvaAssetPaths = GetAssetPaths(InRundown);
133 Объявляет — TArray<const URemoteControlPreset*> Presets;
134 Вызывает Presets.Reserve(AvaAssetPaths.Num())
136 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
138 Перебор — for (const FSoftObjectPath& AvaAssetPath : AvaAssetPaths)
140   Если (const TSharedPtr<FAvaRundownManagedInstance> ManagedInstance = ManagedInstanceCache.GetOrLoadInstance(AvaAssetPath))
142     Если (const URemoteControlPreset* Preset = ManagedInstance->GetRemoteControlPreset())
144       Вызывает Presets.Add(Preset)
149 Возвращает UpdatePageSummary(InRundown, Presets, /*bInForceUpdate*/ false)
```

<a id="sym-837151"></a>

## FAvaRundownPage::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 152 · function

```
bool FAvaRundownPage::UpdatePageSummary(const TArray<const URemoteControlPreset * > & InPresets,bool bInIsPresetChanged)
```

Возвращает результат UpdatePageSummary с аргументами nullptr, InPresets, bInIsPresetChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает UpdatePageSummary(nullptr, InPresets, bInIsPresetChanged)
```

<a id="sym-837152"></a>

## FAvaRundownPage::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 157 · function

```
bool FAvaRundownPage::UpdatePageSummary(const UAvaRundown * InRundown,const TArray<const URemoteControlPreset * > & InPresets,bool bInForceUpdate)
```

AST · строки 157–219

```
159 Объявляет — const bool bShouldUpdateDescription = bInForceUpdate ? true : !HasPageSummary();
160 Если (!IsValidPage() || IsTemplate() || (InPresets.IsEmpty() && !HasCommands(InRundown)) || !bShouldUpdateDescription)
162   Возвращает false
165 Объявляет — TSortedMap<int32, FText> OrderedDescription;
167 Объявляет — int32 DisplayIndexOffset = 0;
169 Перебор — for (const URemoteControlPreset* Preset : InPresets)
171   Перебор — for (const URCVirtualPropertyBase* VirtualProperty : Preset->GetControllers())
173     Если (!FAvaPlayableRemoteControlValues::ShouldIgnoreController(VirtualProperty))
175       Объявляет — FString StringValue = VirtualProperty->GetDisplayValueAsString();
176       Объявляет — const FText TextToAdd = FText::FromString(StringValue);
177       Если (!TextToAdd.IsEmptyOrWhitespace())
179         Записывает в OrderedDescription.FindOrAdd(VirtualProperty->DisplayIndex + DisplayIndexOffset) значение TextToAdd
183   Обновляет DisplayIndexOffset операцией += с Preset->GetNumControllers()
187 Если (InRundown)
189   Вызывает ForEachInstancedCommands([&OrderedDescription, &DisplayIndexOffset](const FAvaRundownPageCommand& InCommand, const FAvaRundownPage&) { OrderedDescription.FindOrAdd(DisplayIndexOffset) = InCommand.GetDescription(); ++DisplayIndexOffset; }, InRundown, /*bInDirectOnly*/ false)
196 Если (!OrderedDescription.IsEmpty())
198   Объявляет — FFormatOrderedArguments InitialDescription;
199   Вызывает InitialDescription.Reserve(OrderedDescription.Num())
201   Объявляет — constexpr int32 FinishDescriptionWhenExceedLimit = 50;
202   Объявляет — int32 CurrentLength = 0;
203   Перебор — for (const TPair<int32, FText>& OrderedValue : OrderedDescription)
205     Вызывает InitialDescription.Add(OrderedValue.Value)
206     Обновляет CurrentLength операцией += с OrderedValue.Value.ToString().Len()
207     Если (CurrentLength >= FinishDescriptionWhenExceedLimit)
209       Вызывает InitialDescription.Add(LOCTEXT("EndOfDescription", "..."))
210       Выходит из ближайшего цикла или switch — break;
214   Записывает в PageSummary значение FText::Join(LOCTEXT("DescriptionDelimiter", " / "), InitialDescription)
215   Возвращает true
218 Возвращает false
```

<a id="sym-837153"></a>

## FAvaRundownPage::UpdatePageSummary::__anon1cc66c900102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 190 · function

```
FAvaRundownPage::UpdatePageSummary::__anon1cc66c900102(const FAvaRundownPageCommand& InCommand, const FAvaRundownPage&)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [&OrderedDescription, &DisplayIndexOffset]
191 Записывает в OrderedDescription.FindOrAdd(DisplayIndexOffset) значение InCommand.GetDescription()
192 Операция — ++DisplayIndexOffset
```

<a id="sym-837154"></a>

## FAvaRundownPage::UpdateTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 221 · function

```
bool FAvaRundownPage::UpdateTransitionLogic()
```

AST · строки 221–235

```
223 Вызывает check(IsTemplate())
224 Если (const UObject* LoadedSourceAsset = AssetPath.TryLoad())
226   Если (const IAvaSceneInterface* SceneInterface = FAvaRundownPageAssetUtils::GetSceneInterface(LoadedSourceAsset))
228     Объявляет — const IAvaTransitionBehavior* TransitionBehavior = FAvaRundownPageAssetUtils::FindTransitionBehavior(SceneInterface);
229     Записывает в bHasTransitionLogic значение TransitionBehavior ? TransitionBehavior->IsEnabled() : false
230     Записывает в TransitionLayerTag значение TransitionBehavior ? TransitionBehavior->GetTransitionLayer() : FAvaTagHandle()
231     Записывает в TransitionMode значение TransitionBehavior ? TransitionBehavior->GetInstancingMode() : EAvaTransitionInstancingMode::New
234 Возвращает false
```

<a id="sym-837155"></a>

## FAvaRundownPage::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 237 · function

```
bool FAvaRundownPage::HasTransitionLogic(const UAvaRundown * InRundown) const
```

AST · строки 237–247

```
239 Объявляет — const FAvaRundownPage& Template = ResolveTemplate(InRundown);
240 Если (Template.IsValidPage())
243   Возвращает Template.IsComboTemplate() || Template.bHasTransitionLogic
246 Возвращает bHasTransitionLogic
```

<a id="sym-837156"></a>

## FAvaRundownPage::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 249 · function

```
FAvaTagHandle FAvaRundownPage::GetTransitionLayer(const UAvaRundown * InRundown,int32 InTemplateIndex) const
```

AST · строки 249–253

```
251 Объявляет — const FAvaRundownPage& Template = GetTemplate(InRundown, InTemplateIndex);
252 Возвращает Template.IsValidPage() ? Template.TransitionLayerTag : TransitionLayerTag
```

<a id="sym-837157"></a>

## FAvaRundownPage::GetTransitionLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 255 · function

```
TArray<FAvaTagHandle> FAvaRundownPage::GetTransitionLayers(const UAvaRundown * InRundown) const
```

AST · строки 255–272

```
257 Объявляет — TArray<FAvaTagHandle> TransitionLayers;
259 Объявляет — const int32 NumTemplates = GetNumTemplates(InRundown);
260 Вызывает TransitionLayers.Reserve(NumTemplates)
262 Цикл — for(int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
264   Объявляет — const FAvaRundownPage& Template = GetTemplate(InRundown, TemplateIndex);
265   Если (Template.IsValidPage())
267     Вызывает TransitionLayers.Add(Template.TransitionLayerTag)
271 Возвращает TransitionLayers
```

<a id="sym-837158"></a>

## FAvaRundownPage::GetTransitionMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 274 · function

```
EAvaTransitionInstancingMode FAvaRundownPage::GetTransitionMode(const UAvaRundown * InRundown,int32 InTemplateIndex) const
```

AST · строки 274–278

```
276 Объявляет — const FAvaRundownPage& Template = GetTemplate(InRundown, InTemplateIndex);
277 Возвращает Template.IsValidPage() ? Template.TransitionMode : TransitionMode
```

<a id="sym-837159"></a>

## FAvaRundownPage::GetTransitionModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 280 · function

```
TArray<EAvaTransitionInstancingMode> FAvaRundownPage::GetTransitionModes(const UAvaRundown * InRundown) const
```

AST · строки 280–297

```
282 Объявляет — TArray<EAvaTransitionInstancingMode> TransitionModes;
284 Объявляет — const int32 NumTemplates = GetNumTemplates(InRundown);
285 Вызывает TransitionModes.Reserve(NumTemplates)
287 Цикл — for(int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
289   Объявляет — const FAvaRundownPage& Template = GetTemplate(InRundown, TemplateIndex);
290   Если (Template.IsValidPage())
292     Вызывает TransitionModes.Add(Template.TransitionMode)
296 Возвращает TransitionModes
```

<a id="sym-837160"></a>

## FAvaRundownPage::AppendPageProgramStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 299 · function

```
int32 FAvaRundownPage::AppendPageProgramStatuses(const UAvaRundown * InParentRundown,TArray<FAvaRundownChannelPageStatus> & OutPageStatuses) const
```

AST · строки 299–418

```
301 Если (!InParentRundown || IsTemplate())
303   Возвращает 0
306 Объявляет — const int32 PreviousNumStatuses = OutPageStatuses.Num();
309 Если (!HasAssets(*InParentRundown) && HasCommands(InParentRundown))
312   Вызывает OutPageStatuses.Add({EAvaBroadcastChannelType::Program, EAvaRundownPageStatus::Available, /*bNeedsSync*/ false})
313   Возвращает OutPageStatuses.Num() - PreviousNumStatuses
316 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
317 Объявляет — FAvaPlaybackManager& PlaybackManager = InParentRundown->GetPlaybackManager();
318 Объявляет — const FSoftObjectPath ResolvedAssetPath = GetAssetPath(InParentRundown);
319 Объявляет — const FString ChannelName = GetChannelName().ToString();
320 Объявляет — const UAvaRundownPagePlayer* ProgramPagePlayer = InParentRundown->FindPlayerForProgramPage(GetPageId());
321 Объявляет — const bool bIsPagePlaying = ProgramPagePlayer ? ProgramPagePlayer->IsPlaying() : false;
322 Объявляет — const FAvaPlaybackInstance* LocalPlaybackInstance = ProgramPagePlayer ? ProgramPagePlayer->GetPlaybackInstance() : nullptr;
323 Объявляет — const FGuid LocalPlaybackInstanceId = LocalPlaybackInstance ? LocalPlaybackInstance->GetInstanceId() : FGuid();
325 Объявляет — bool bLocalStatusAdded = false;
327 Объявляет — auto AddLocalProgramStatusOnce = [LocalPlaybackInstance, &PlaybackManager, &bLocalStatusAdded, &OutPageStatuses, bIsPagePlaying, &ResolvedAssetPath, &ChannelName]() { using namespace UE::AvaRundownPage::Private; // Local status is added only once. if (bLocalStatusAdded) { return; } // if page is playing, access the status from the page player's playback instance. if (LocalPlaybackInstance) { OutPageStatuses.Add(GetProgramPageStatus(LocalPlaybackInstance->GetStatus(), bIsPagePlaying, false)); } else { // If the page is not playing, try to find a cached playback instance of the asset for the given channel. constexpr FGuid InvalidId; // Providing an invalid instance id will fallback to searching by channel. if (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = PlaybackManager.FindPlaybackInstance(InvalidId, ResolvedAssetPath, ChannelName)) { OutPageStatuses.Add(GetProgramPageStatus(PlaybackInstance->GetStatus(), bIsPagePlaying, false)); } else { OutPageStatuses.Add(GetProgramPageStatus(PlaybackManager.GetUnloadedPlaybackStatus(ResolvedAssetPath), bIsPagePlaying, false)); } } bLocalStatusAdded = true; };
358 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(GetChannelName());
359 Объявляет — const TArray<UMediaOutput*>& Outputs = Channel.GetMediaOutputs();
360 Объявляет — IAvaPlaybackClient& PlaybackClient = AvaMediaModule.GetPlaybackClient();
362 Объявляет — TSet<FString> AddedServers;
364 Перебор — for (const UMediaOutput* Output : Outputs)
366   Если (Channel.IsMediaOutputRemote(Output))
368     Если (Channel.GetMediaOutputState(Output) != EAvaBroadcastOutputState::Offline)
370       Объявляет — const FString& ServerForOutput = Channel.GetMediaOutputServerName(Output);
372       Если (AddedServers.Contains(ServerForOutput))
374         Переходит к следующей итерации — continue;
377       Вызывает AddedServers.Add(ServerForOutput)
380       Объявляет — TOptional<EAvaPlaybackStatus> PlaybackStatus = PlaybackClient.GetRemotePlaybackStatus(LocalPlaybackInstanceId, ResolvedAssetPath, ChannelName, ServerForOutput);
381       Объявляет — const TOptional<EAvaPlaybackAssetStatus> PlaybackAssetStatus = PlaybackClient.GetRemotePlaybackAssetStatus(ResolvedAssetPath, ServerForOutput);
383       Если (!PlaybackAssetStatus.IsSet())
385         Вызывает PlaybackClient.RequestPlaybackAssetStatus(ResolvedAssetPath, ServerForOutput, false)
388       Объявляет — using namespace UE::AvaRundownPage::Private;
389       Если (!PlaybackStatus.IsSet())
391         Вызывает PlaybackClient.RequestPlayback(LocalPlaybackInstanceId, ResolvedAssetPath, ChannelName, EAvaPlaybackAction::Status)
393         Записывает в PlaybackStatus значение PlaybackAssetStatus.IsSet() ? GetPlaybackStatus(PlaybackAssetStatus.GetValue()) : EAvaPlaybackStatus::Unknown
396       Объявляет — const bool bAssetNeedsSync = PlaybackAssetStatus.IsSet() && PlaybackAssetStatus.GetValue() == EAvaPlaybackAssetStatus::NeedsSync;
397       Вызывает OutPageStatuses.Add(GetProgramPageStatus(PlaybackStatus.GetValue(), bIsPagePlaying, bAssetNeedsSync))
399     Иначе
401       Вызывает OutPageStatuses.Add({EAvaBroadcastChannelType::Program, EAvaRundownPageStatus::Offline, false})
404   Иначе
407     Вызывает AddLocalProgramStatusOnce()
412 Если (Outputs.IsEmpty())
414   Вызывает AddLocalProgramStatusOnce()
417 Возвращает OutPageStatuses.Num() - PreviousNumStatuses
```

<a id="sym-837161"></a>

## FAvaRundownPage::AppendPageProgramStatuses::__anon1cc66c900202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 328 · function

```
FAvaRundownPage::AppendPageProgramStatuses::__anon1cc66c900202()
```

Лямбда AST · строки 328–356

```
327 Захват лямбды — [LocalPlaybackInstance, &PlaybackManager, &bLocalStatusAdded, &OutPageStatuses, bIsPagePlaying, &ResolvedAssetPath, &ChannelName]
329 Объявляет — using namespace UE::AvaRundownPage::Private;
332 Если (bLocalStatusAdded)
334   Завершает вызов без значения
338 Если (LocalPlaybackInstance)
340   Вызывает OutPageStatuses.Add(GetProgramPageStatus(LocalPlaybackInstance->GetStatus(), bIsPagePlaying, false))
342 Иначе
345   Объявляет — constexpr FGuid InvalidId;
346   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = PlaybackManager.FindPlaybackInstance(InvalidId, ResolvedAssetPath, ChannelName))
348     Вызывает OutPageStatuses.Add(GetProgramPageStatus(PlaybackInstance->GetStatus(), bIsPagePlaying, false))
350   Иначе
352     Вызывает OutPageStatuses.Add(GetProgramPageStatus(PlaybackManager.GetUnloadedPlaybackStatus(ResolvedAssetPath), bIsPagePlaying, false))
355 Записывает в bLocalStatusAdded значение true
```

<a id="sym-837162"></a>

## FAvaRundownPage::AppendPagePreviewStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 420 · function

```
int32 FAvaRundownPage::AppendPagePreviewStatuses(const UAvaRundown * InParentRundown,const FName & InPreviewChannelName,TArray<FAvaRundownChannelPageStatus> & OutPageStatuses) const
```

AST · строки 420–463

```
422 Если (!InParentRundown)
424   Возвращает 0
427 Объявляет — const int32 PreviousNumStatuses = OutPageStatuses.Num();
430 Если (!HasAssets(*InParentRundown) && HasCommands(InParentRundown))
432   Вызывает OutPageStatuses.Add({EAvaBroadcastChannelType::Program, EAvaRundownPageStatus::Available, /*bNeedsSync*/ false})
433   Возвращает OutPageStatuses.Num() - PreviousNumStatuses
436 Объявляет — FAvaPlaybackManager& PlaybackManager = InParentRundown->GetPlaybackManager();
437 Объявляет — const FSoftObjectPath ResolvedAssetPath = GetAssetPath(InParentRundown);
441 Если (InParentRundown->IsPagePreviewing(PageId))
443   Вызывает OutPageStatuses.Add({EAvaBroadcastChannelType::Preview, EAvaRundownPageStatus::Previewing, false})
445 Иначе
447   Объявляет — using namespace UE::AvaRundownPage::Private;
448   Объявляет — const FString PreviewChannelName = InPreviewChannelName.IsNone() ? InParentRundown->GetDefaultPreviewChannelName().ToString() : InPreviewChannelName.ToString();
451   Объявляет — constexpr FGuid InvalidId;
452   Если (const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = PlaybackManager.FindPlaybackInstance(InvalidId, ResolvedAssetPath, PreviewChannelName))
454     Вызывает OutPageStatuses.Add(GetPageStatus(EAvaBroadcastChannelType::Preview, PlaybackInstance->GetStatus(), false, false))
456   Иначе
458     Вызывает OutPageStatuses.Add(GetPageStatus(EAvaBroadcastChannelType::Preview, PlaybackManager.GetUnloadedPlaybackStatus(ResolvedAssetPath), false, false))
462 Возвращает OutPageStatuses.Num() - PreviousNumStatuses
```

<a id="sym-837163"></a>

## FAvaRundownPage::GetPageStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 465 · function

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPageStatuses(const UAvaRundown * InParentRundown) const
```

AST · строки 465–481

```
467 Объявляет — TArray<FAvaRundownChannelPageStatus> Statuses;
468 Если (InParentRundown)
472   Вызывает Statuses.Reserve(IsTemplate() ? 1 : 2)
474   Если (!IsTemplate())
476     Вызывает AppendPageProgramStatuses(InParentRundown, Statuses)
478   Вызывает AppendPagePreviewStatuses(InParentRundown, InParentRundown->GetDefaultPreviewChannelName(), Statuses)
480 Возвращает Statuses
```

<a id="sym-837164"></a>

## FAvaRundownPage::GetPageContextualStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 483 · function

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPageContextualStatuses(const UAvaRundown * InParentRundown) const
```

AST · строки 483–500

```
485 Объявляет — TArray<FAvaRundownChannelPageStatus> Statuses;
486 Если (InParentRundown)
488   Вызывает Statuses.Reserve(1)
490   Если (!IsTemplate())
492     Вызывает AppendPageProgramStatuses(InParentRundown, Statuses)
494   Иначе
496     Вызывает AppendPagePreviewStatuses(InParentRundown, InParentRundown->GetDefaultPreviewChannelName(), Statuses)
499 Возвращает Statuses
```

<a id="sym-837165"></a>

## FAvaRundownPage::GetPageProgramStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 502 · function

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPageProgramStatuses(const UAvaRundown * InParentRundown) const
```

AST · строки 502–511

```
504 Объявляет — TArray<FAvaRundownChannelPageStatus> Statuses;
505 Если (InParentRundown && !IsTemplate())
507   Вызывает Statuses.Reserve(1)
508   Вызывает AppendPageProgramStatuses(InParentRundown, Statuses)
510 Возвращает Statuses
```

<a id="sym-837166"></a>

## FAvaRundownPage::GetPagePreviewStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 513 · function

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPagePreviewStatuses(const UAvaRundown * InParentRundown,const FName & InPreviewChannelName) const
```

AST · строки 513–522

```
515 Объявляет — TArray<FAvaRundownChannelPageStatus> Statuses;
516 Если (InParentRundown)
518   Вызывает Statuses.Reserve(1)
519   Вызывает AppendPagePreviewStatuses(InParentRundown, InPreviewChannelName, Statuses)
521 Возвращает Statuses
```

<a id="sym-837167"></a>

## FAvaRundownPage::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 524 · function

```
FSoftObjectPath FAvaRundownPage::GetAssetPath(const UAvaRundown * InRundown,int32 InTemplateIndex) const
```

AST · строки 524–528

```
526 Объявляет — const FAvaRundownPage& Template = GetTemplate(InRundown, InTemplateIndex);
527 Возвращает Template.IsValidPage() ? Template.AssetPath : AssetPath
```

<a id="sym-837168"></a>

## FAvaRundownPage::GetAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 530 · function

```
TArray<FSoftObjectPath> FAvaRundownPage::GetAssetPaths(const UAvaRundown * InRundown) const
```

AST · строки 530–547

```
532 Объявляет — TArray<FSoftObjectPath> AssetPaths;
534 Объявляет — const int32 NumTemplates = GetNumTemplates(InRundown);
535 Вызывает AssetPaths.Reserve(NumTemplates)
537 Цикл — for(int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
539   Объявляет — const FAvaRundownPage& Template = GetTemplate(InRundown, TemplateIndex);
540   Если (Template.IsValidPage())
542     Вызывает AssetPaths.Add(Template.AssetPath)
546 Возвращает AssetPaths
```

<a id="sym-837169"></a>

## FAvaRundownPage::HasAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 549 · function

```
bool FAvaRundownPage::HasAssets(const UAvaRundown & InRundown) const
```

AST · строки 549–561

```
551 Объявляет — const int32 NumTemplates = GetNumTemplates(&InRundown);
552 Цикл — for(int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
554   Объявляет — const FAvaRundownPage& Template = GetTemplate(&InRundown, TemplateIndex);
555   Если (Template.IsValidPage() && !Template.AssetPath.IsNull())
557     Возвращает true
560 Возвращает false
```

<a id="sym-837170"></a>

## FAvaRundownPage::UpdateAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 563 · function

```
bool FAvaRundownPage::UpdateAsset(const FSoftObjectPath & InAssetPath,bool bInReimportPage)
```

AST · строки 563–585

```
565 Если (IsComboTemplate())
567   Вызывает UE_LOGF(LogAvaRundown, Error, "Can't update asset on a combo page directly.")
568   Возвращает false
571 Если (InAssetPath != AssetPath || bInReimportPage)
573   Записывает в AssetPath значение InAssetPath
575   Если (!HasPageFriendlyName())
578     Записывает в PageName значение InAssetPath.GetAssetName()
581   Вызывает UpdateTransitionLogic()
582   Возвращает true
584 Возвращает false
```

<a id="sym-837171"></a>

## FAvaRundownPage::HasCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 587 · function

```
bool FAvaRundownPage::HasCommands(const UAvaRundown * InRundown) const
```

AST · строки 587–631

```
590 Объявляет — auto HasValidCommands = [](const TArray<FInstancedStruct>& InCommands) -> bool { for (const FInstancedStruct& Command : InCommands) { if (Command.GetPtr<FAvaRundownPageCommand>()) { return true; } } return false; };
603 Если (HasValidCommands(InstancedCommands))
605   Возвращает true
608 Объявляет — const FAvaRundownPage& DirectTemplate = ResolveTemplate(InRundown);
609 Если (DirectTemplate.IsValidPage())
611   Если (!IsTemplate() // Already checked if this is a template. && HasValidCommands(DirectTemplate.InstancedCommands))
614     Возвращает true
618   Перебор — for (const int32 SubTemplateId : DirectTemplate.GetCombinedTemplateIds())
620     Объявляет — const FAvaRundownPage& SubTemplate = InRundown->GetPage(SubTemplateId);
621     Если (SubTemplate.IsValidPage())
623       Если (HasValidCommands(SubTemplate.InstancedCommands))
625         Возвращает true
630 Возвращает false
```

<a id="sym-837172"></a>

## FAvaRundownPage::HasCommands::__anon1cc66c900302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 591 · function

```
bool FAvaRundownPage::HasCommands::__anon1cc66c900302(const TArray<FInstancedStruct>& InCommands)
```

Лямбда AST · строки 591–600

```
590 Захват лямбды — []
592 Перебор — for (const FInstancedStruct& Command : InCommands)
594   Если (Command.GetPtr<FAvaRundownPageCommand>())
596     Возвращает true
599 Возвращает false
```

<a id="sym-837173"></a>

## FAvaRundownPage::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 633 · function

```
FName FAvaRundownPage::GetChannelName() const
```

AST · строки 633–636

```
635 Возвращает UAvaBroadcast::Get().GetChannelName(OutputChannel)
```

<a id="sym-837174"></a>

## FAvaRundownPage::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 638 · function

```
void FAvaRundownPage::SetChannelName(FName InChannelName)
```

AST · строки 638–647

```
640 Записывает в OutputChannel значение UAvaBroadcast::Get().GetChannelIndex(InChannelName)
641 Если (OutputChannel == INDEX_NONE)
643   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Channel %ls was not found in broadcast channels, using %ls instead.", *InChannelName.ToString(), *UAvaBroadcast::Get().GetChannelName(0).ToString())
645   Записывает в OutputChannel значение 0
```

<a id="sym-837175"></a>

## FAvaRundownPage::PruneRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 649 · function

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::PruneRemoteControlValues(const FAvaPlayableRemoteControlValues & InRemoteControlValues)
```

Возвращает результат RemoteControlValues.PruneRemoteControlValues с аргументами InRemoteControlValues. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает RemoteControlValues.PruneRemoteControlValues(InRemoteControlValues)
```

<a id="sym-837176"></a>

## FAvaRundownPage::UpdateRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 654 · function

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::UpdateRemoteControlValues(const FAvaPlayableRemoteControlValues & InRemoteControlValues,bool bInUpdateDefaults)
```

Возвращает результат RemoteControlValues.UpdateRemoteControlValues с аргументами InRemoteControlValues, bInUpdateDefaults. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает RemoteControlValues.UpdateRemoteControlValues(InRemoteControlValues, bInUpdateDefaults)
```

<a id="sym-837177"></a>

## FAvaRundownPage::SetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 659 · function

```
void FAvaRundownPage::SetRemoteControlEntityValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

Передаёт управление RemoteControlValues.SetEntityValue с аргументами InId, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает RemoteControlValues.SetEntityValue(InId, InValue)
```

<a id="sym-837178"></a>

## FAvaRundownPage::SetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 664 · function

```
void FAvaRundownPage::SetRemoteControlControllerValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

Передаёт управление RemoteControlValues.SetControllerValue с аргументами InId, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает RemoteControlValues.SetControllerValue(InId, InValue)
```

<a id="sym-837179"></a>

## FAvaRundownPage::GetDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 669 · function

```
bool FAvaRundownPage::GetDefaultRemoteControlValues(const UAvaRundown * InRundown,bool bInUseTemplateValues,FAvaPlayableRemoteControlValues & OutValues) const
```

AST · строки 669–700

```
671 Если (bInUseTemplateValues)
673   Если (!IsTemplate())
675     Объявляет — const FAvaRundownPage& PageTemplate = ResolveTemplate(InRundown);
676     Если (PageTemplate.IsValidPage())
678       Записывает в OutValues значение PageTemplate.GetRemoteControlValues()
679       Возвращает true
683   Возвращает false
686 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
688 Перебор — for (const FSoftObjectPath& PageAssetPath : GetAssetPaths(InRundown))
690   Объявляет — const TSharedPtr<FAvaRundownManagedInstance> ManagedInstance = ManagedInstanceCache.GetOrLoadInstance(PageAssetPath);
691   Если (!ManagedInstance)
693     Возвращает false
696   Вызывает OutValues.Merge(ManagedInstance->GetDefaultRemoteControlValues())
699 Возвращает true
```

<a id="sym-837180"></a>

## FAvaRundownPage::GetDefaultEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 702 · function

```
bool FAvaRundownPage::GetDefaultEntityValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,FAvaPlayableRemoteControlValue & OutValue) const
```

AST · строки 702–746

```
704 Если (bInUseTemplateValues)
706   Если (!IsTemplate())
708     Объявляет — const FAvaRundownPage& PageTemplate = ResolveTemplate(InRundown);
709     Если (PageTemplate.IsValidPage())
711       Объявляет — const FAvaPlayableRemoteControlValues& PageValues = PageTemplate.GetRemoteControlValues();
712       Если (PageValues.HasEntityValue(InId))
714         Записывает в OutValue значение *PageValues.GetEntityValue(InId)
715         Возвращает true
720   Возвращает false
723 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
725 Перебор — for (const FSoftObjectPath& PageAssetPath : GetAssetPaths(InRundown))
727   Объявляет — const TSharedPtr<FAvaRundownManagedInstance> ManagedInstance = ManagedInstanceCache.GetOrLoadInstance(PageAssetPath);
728   Если (!ManagedInstance)
730     Возвращает false
733   Объявляет — const FAvaPlayableRemoteControlValues& DefaultValues = ManagedInstance->GetDefaultRemoteControlValues();
734   Если (DefaultValues.HasEntityValue(InId))
736     Объявляет — const FAvaPlayableRemoteControlValue* const EntityValue = DefaultValues.GetEntityValue(InId);
737     Если (EntityValue)
739       Записывает в OutValue значение *EntityValue
740       Возвращает true
745 Возвращает false
```

<a id="sym-837181"></a>

## FAvaRundownPage::GetDefaultControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 748 · function

```
bool FAvaRundownPage::GetDefaultControllerValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,FAvaPlayableRemoteControlValue & OutValue) const
```

AST · строки 748–792

```
750 Если (bInUseTemplateValues)
752   Если (!IsTemplate())
754     Объявляет — const FAvaRundownPage& PageTemplate = ResolveTemplate(InRundown);
755     Если (PageTemplate.IsValidPage())
757       Объявляет — const FAvaPlayableRemoteControlValues& PageValues = PageTemplate.GetRemoteControlValues();
758       Если (PageValues.HasControllerValue(InId))
760         Записывает в OutValue значение *PageValues.GetControllerValue(InId)
761         Возвращает true
766   Возвращает false
769 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
771 Перебор — for (const FSoftObjectPath& PageAssetPath : GetAssetPaths(InRundown))
773   Объявляет — const TSharedPtr<FAvaRundownManagedInstance> ManagedInstance = ManagedInstanceCache.GetOrLoadInstance(PageAssetPath);
774   Если (!ManagedInstance)
776     Возвращает false
779   Объявляет — const FAvaPlayableRemoteControlValues& DefaultValues = ManagedInstance->GetDefaultRemoteControlValues();
780   Если (DefaultValues.HasControllerValue(InId))
782     Объявляет — const FAvaPlayableRemoteControlValue* const ControllerValue = DefaultValues.GetControllerValue(InId);
783     Если (ControllerValue)
785       Записывает в OutValue значение *ControllerValue
786       Возвращает true
791 Возвращает false
```

<a id="sym-837182"></a>

## FAvaRundownPage::IsDefaultEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 794 · function

```
bool FAvaRundownPage::IsDefaultEntityValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues) const
```

AST · строки 794–811

```
796 Объявляет — FAvaPlayableRemoteControlValue DefaultValue;
797 Если (GetDefaultEntityValue(InRundown, InId, bInUseTemplateValues, DefaultValue))
799   Если (RemoteControlValues.HasEntityValue(InId))
801     Если (const FAvaPlayableRemoteControlValue* Value = RemoteControlValues.GetEntityValue(InId))
803       Если (Value->IsSameValueAs(DefaultValue))
805         Возвращает true
810 Возвращает false
```

<a id="sym-837183"></a>

## FAvaRundownPage::IsDefaultControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 813 · function

```
bool FAvaRundownPage::IsDefaultControllerValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues) const
```

AST · строки 813–830

```
815 Объявляет — FAvaPlayableRemoteControlValue DefaultValue;
816 Если (GetDefaultControllerValue(InRundown, InId, bInUseTemplateValues, DefaultValue))
818   Если (RemoteControlValues.HasControllerValue(InId))
820     Если (const FAvaPlayableRemoteControlValue* Value = RemoteControlValues.GetControllerValue(InId))
822       Если (Value->IsSameValueAs(DefaultValue))
824         Возвращает true
829 Возвращает false
```

<a id="sym-837184"></a>

## FAvaRundownPage::ResetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 832 · function

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::ResetRemoteControlValues(const UAvaRundown * InRundown,bool bInUseTemplateValues,bool bInIsDefault)
```

AST · строки 832–840

```
834 Объявляет — FAvaPlayableRemoteControlValues DefaultValues;
835 Если (GetDefaultRemoteControlValues(InRundown, bInUseTemplateValues, DefaultValues))
837   Возвращает RemoteControlValues.ResetRemoteControlValues(DefaultValues, bInIsDefault)
839 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-837185"></a>

## FAvaRundownPage::ResetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 842 · function

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::ResetRemoteControlEntityValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,bool bInIsDefault)
```

AST · строки 842–850

```
844 Объявляет — FAvaPlayableRemoteControlValue DefaultValue;
845 Если (GetDefaultEntityValue(InRundown, InId, bInUseTemplateValues, DefaultValue))
847   Возвращает RemoteControlValues.ResetRemoteControlEntityValue(InId, DefaultValue, bInIsDefault)
849 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-837186"></a>

## FAvaRundownPage::ResetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 852 · function

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::ResetRemoteControlControllerValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,bool bInIsDefault)
```

AST · строки 852–860

```
854 Объявляет — FAvaPlayableRemoteControlValue DefaultValue;
855 Если (GetDefaultControllerValue(InRundown, InId, bInUseTemplateValues, DefaultValue))
857   Возвращает RemoteControlValues.ResetRemoteControlControllerValue(InId, DefaultValue, bInIsDefault)
859 Возвращает EAvaPlayableRemoteControlChanges::None
```

<a id="sym-837187"></a>

## FAvaRundownPage::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 862 · function

```
void FAvaRundownPage::PostLoad()
```

AST · строки 862–864

```
863 Пустое тело функции.
```

<a id="sym-837188"></a>

## FAvaRundownPage::GetNumTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 866 · function

```
int32 FAvaRundownPage::GetNumTemplates(const UAvaRundown * InRundown) const
```

AST · строки 866–875

```
868 Объявляет — const FAvaRundownPage& Template = ResolveTemplate(InRundown);
869 Если (Template.IsValidPage())
871   Объявляет — const int32 NumCombinedTemplates = Template.CombinedTemplateIds.Num();
872   Возвращает NumCombinedTemplates > 0 ? NumCombinedTemplates : 1
874 Возвращает 0
```

<a id="sym-837189"></a>

## FAvaRundownPage::GetTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 877 · function

```
const FAvaRundownPage & FAvaRundownPage::GetTemplate(const UAvaRundown * InRundown,int32 InIndex) const
```

Границы Ctags · строки 877–903

```
879 Объявляет — const FAvaRundownPage& Template = ResolveTemplate(InRundown);
881 Если (Template.IsValidPage() && Template.CombinedTemplateIds.Num())
883   Если (Template.CombinedTemplateIds.IsValidIndex(InIndex))
886     Объявляет — const FAvaRundownPage& OtherTemplate = InRundown->GetPage(Template.CombinedTemplateIds[InIndex]);
887     Если (OtherTemplate.IsValidPage())
889       Возвращает OtherTemplate
892     Вызывает UE_LOGF(LogAvaRundown, Error, "Internal error while accessing page %d's template (%d index %d): reference to template Id %d is not valid.", GetPageId(), Template.GetPageId(), InIndex, Template.CombinedTemplateIds[InIndex])
897   Вызывает UE_LOGF(LogAvaRundown, Error, "Internal error while accessing page %d's template (%d): specified index %d is not valid.", GetPageId(), Template.GetPageId(), InIndex)
902 Возвращает Template
```

<a id="sym-837190"></a>

## FAvaRundownPage::ResolveTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 905 · function

```
const FAvaRundownPage & FAvaRundownPage::ResolveTemplate(const UAvaRundown * InRundown) const
```

Границы Ctags · строки 905–937

```
907 Если (IsTemplate())
909   Возвращает *this
912 Если (IsValid(InRundown))
914   Если (InRundown->GetTemplatePages().PageIndices.Contains(GetPageId()))
916     Вызывает UE_LOGF(LogAvaRundown, Warning, "PageId %d is in the template list but has \"IsTemplate\" flag to false.", GetPageId())
920     Возвращает *this
923   Если (InRundown->GetInstancedPages().PageIndices.Contains(GetPageId()))
925     Если (const int32* TemplateIdxPtr = InRundown->GetTemplatePages().PageIndices.Find(GetTemplateId()))
927       Возвращает InRundown->GetTemplatePages().Pages[*TemplateIdxPtr]
930     Вызывает UE_LOGF(LogAvaRundown, Error, "PageId [%d] is an instanced page, has template id [%d], but that template doesn't exist.", GetPageId(), GetTemplateId())
936 Возвращает NullPage
```

<a id="sym-837191"></a>

## FAvaRundownPage::IsTemplateMatchingByValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 939 · function

```
bool FAvaRundownPage::IsTemplateMatchingByValue(const FAvaRundownPage & InTemplatePage) const
```

AST · строки 939–958

```
941 Если (!IsTemplate() || !InTemplatePage.IsTemplate())
943   Возвращает false
946 Если (AssetPath != InTemplatePage.AssetPath)
948   Возвращает false
951 Если (!RemoteControlValues.HasSameEntityValues(InTemplatePage.RemoteControlValues) || !RemoteControlValues.HasSameControllerValues(InTemplatePage.RemoteControlValues))
954   Возвращает false
957 Возвращает true
```

<a id="sym-837192"></a>

## FAvaRundownPage::LoadInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 960 · function

```
void FAvaRundownPage::LoadInstancedCommands(const TArray<FAvaRundownPageCommandData> & InCommands)
```

AST · строки 960–976

```
962 Вызывает InstancedCommands.Reset(InCommands.Num())
964 Цикл — for (int32 CommandIndex = 0; CommandIndex < InCommands.Num(); ++CommandIndex)
966   Объявляет — const FAvaRundownPageCommandData& CommandData = InCommands[CommandIndex];
967   Объявляет — FInstancedStruct CommandInstance;
968   Если (UScriptStruct* CommandStruct = UClass::TryFindTypeSlow<UScriptStruct>(CommandData.Name))
970     Вызывает CommandInstance.InitializeAs(CommandStruct)
971     Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
972     Вызывает DeserializeRundownPageCommandFromJson(CommandInstance.GetMutablePtr<FAvaRundownPageCommand>(), *CommandStruct, CommandData.Payload)
974   Вызывает InstancedCommands.Add(MoveTemp(CommandInstance))
```

<a id="sym-837193"></a>

## FAvaRundownPage::SaveInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 978 · function

```
TArray<FAvaRundownPageCommandData> FAvaRundownPage::SaveInstancedCommands() const
```

AST · строки 978–999

```
980 Объявляет — TArray<FAvaRundownPageCommandData> Commands;
981 Вызывает Commands.SetNum(InstancedCommands.Num())
982 Цикл — for (int32 CommandIndex = 0; CommandIndex < InstancedCommands.Num(); ++CommandIndex)
984   Если (const FAvaRundownPageCommand* Command = InstancedCommands[CommandIndex].GetPtr<FAvaRundownPageCommand>())
986     Если (UScriptStruct* CommandStruct = const_cast<UScriptStruct*>(InstancedCommands[CommandIndex].GetScriptStruct()))
988       Записывает в Commands[CommandIndex].Name значение FSoftObjectPath(CommandStruct).ToString()
989       Вызывает UE::AvaMedia::RundownSerializationUtils::SerializeRundownPageCommandToJsonString(Command, *CommandStruct, Commands[CommandIndex].Payload)
990       Переходит к следующей итерации — continue;
995   Вызывает Commands[CommandIndex].Name.Empty()
996   Вызывает Commands[CommandIndex].Payload.Empty()
998 Возвращает Commands
```

<a id="sym-837194"></a>

## FAvaRundownPage::SetInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 1001 · function

```
void FAvaRundownPage::SetInstancedCommands(const TArray<FInstancedStruct> & InInstancedCommands)
```

Выполняет присваивание InstancedCommands из InInstancedCommands. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1001–1004

```
1003 Записывает в InstancedCommands значение InInstancedCommands
```

<a id="sym-837195"></a>

## FAvaRundownPage::ForEachInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 1006 · function

```
void FAvaRundownPage::ForEachInstancedCommands(TFunctionRef<void (const FAvaRundownPageCommand &,const FAvaRundownPage &)> InFunction,const UAvaRundown * InRundown,bool bInDirectOnly) const
```

AST · строки 1006–1047

```
1008 Объявляет — auto CallOnCommands = [&InFunction, this](const TArray<FInstancedStruct>& InCommands) { for (const FInstancedStruct& Command : InCommands) { if (const FAvaRundownPageCommand* CommandPtr = Command.GetPtr<FAvaRundownPageCommand>()) { InFunction(*CommandPtr, *this); } } };
1020 Вызывает CallOnCommands(InstancedCommands)
1023 Если (bInDirectOnly || !InRundown)
1025   Завершает вызов без значения
1029 Объявляет — const FAvaRundownPage& DirectTemplate = ResolveTemplate(InRundown);
1030 Если (DirectTemplate.IsValidPage())
1032   Если (!IsTemplate())
1034     Вызывает CallOnCommands(DirectTemplate.InstancedCommands)
1038   Перебор — for (const int32 SubTemplateId : DirectTemplate.GetCombinedTemplateIds())
1040     Объявляет — const FAvaRundownPage& SubTemplate = InRundown->GetPage(SubTemplateId);
1041     Если (SubTemplate.IsValidPage())
1043       Вызывает CallOnCommands(SubTemplate.InstancedCommands)
```

<a id="sym-837196"></a>

## FAvaRundownPage::ForEachInstancedCommands::__anon1cc66c900402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPage.cpp, строка 1009 · function

```
FAvaRundownPage::ForEachInstancedCommands::__anon1cc66c900402(const TArray<FInstancedStruct>& InCommands)
```

Лямбда AST · строки 1009–1017

```
1008 Захват лямбды — [&InFunction, this]
1010 Перебор — for (const FInstancedStruct& Command : InCommands)
1012   Если (const FAvaRundownPageCommand* CommandPtr = Command.GetPtr<FAvaRundownPageCommand>())
1014     Вызывает InFunction(*CommandPtr, *this)
```

<a id="sym-837197"></a>

## UE::AvaRundownPageAssetUtils::Private::GetInterfaceFromAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageAssetUtils.cpp, строка 17 · function

```
const InInterfaceType * UE::AvaRundownPageAssetUtils::Private::GetInterfaceFromAsset(const UObject * InLoadedAsset)
```

AST · строки 17–31

```
19 Если (const InInterfaceType* const Interface = Cast<InInterfaceType>(InLoadedAsset))
21   Возвращает Interface
23 Если (const UWorld* const World = Cast<UWorld>(InLoadedAsset))
25   Если (const AAvaScene* AvaScene = AAvaScene::GetScene(World->PersistentLevel, false))
27     Возвращает static_cast<const InInterfaceType*>(AvaScene)
30 Возвращает nullptr
```

<a id="sym-837198"></a>

## FAvaRundownPageAssetUtils::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageAssetUtils.cpp, строка 34 · function

```
const IAvaSceneInterface * FAvaRundownPageAssetUtils::GetSceneInterface(const UObject * InLoadedAsset)
```

AST · строки 34–38

```
36 Объявляет — using namespace UE::AvaRundownPageAssetUtils::Private;
37 Возвращает GetInterfaceFromAsset<IAvaSceneInterface>(InLoadedAsset)
```

<a id="sym-837199"></a>

## FAvaRundownPageAssetUtils::FindTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageAssetUtils.cpp, строка 40 · function

```
const IAvaTransitionBehavior * FAvaRundownPageAssetUtils::FindTransitionBehavior(const IAvaSceneInterface * InSceneInterface)
```

AST · строки 40–66

```
42 Если (!InSceneInterface)
44   Возвращает nullptr
47 Объявляет — ULevel* SceneLevel = InSceneInterface->GetSceneLevel();
48 Если (!SceneLevel)
50   Возвращает nullptr
55 Если (const UWorld* SceneWorld = SceneLevel->GetWorld())
57   Если (const UAvaTransitionSubsystem* TransitionSubsystem = SceneWorld->GetSubsystem<UAvaTransitionSubsystem>())
59     Возвращает TransitionSubsystem->GetTransitionBehavior(SceneLevel)
65 Возвращает UAvaTransitionSubsystem::FindTransitionBehavior(SceneLevel)
```

<a id="sym-837200"></a>

## FAvaRundownPageAssetUtils::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageAssetUtils.h, строка 23 · prototype

```
const IAvaSceneInterface * FAvaRundownPageAssetUtils::GetSceneInterface(const UObject * InLoadedAsset)
```

[Разбор связанной реализации](symbols-0838.md#sym-837198)

<a id="sym-837201"></a>

## FAvaRundownPageAssetUtils::FindTransitionBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageAssetUtils.h, строка 24 · prototype

```
const IAvaTransitionBehavior * FAvaRundownPageAssetUtils::FindTransitionBehavior(const IAvaSceneInterface * InSceneInterface)
```

[Разбор связанной реализации](symbols-0838.md#sym-837199)

<a id="sym-837202"></a>

## UE::AvaRundownPageLoadingManager::Private::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 10 · function

```
bool UE::AvaRundownPageLoadingManager::Private::IsLoaded(EAvaPlaybackStatus InStatus)
```

AST · строки 10–29

```
12 Выбор ветви — switch (InStatus)
14   Ветка EAvaPlaybackStatus::Unknown
15   Ветка EAvaPlaybackStatus::Missing
16   Ветка EAvaPlaybackStatus::Syncing
17   Ветка EAvaPlaybackStatus::Available
18   Ветка EAvaPlaybackStatus::Loading
19     Возвращает false
20   Ветка EAvaPlaybackStatus::Loaded
21   Ветка EAvaPlaybackStatus::Starting
22   Ветка EAvaPlaybackStatus::Stopping
23   Ветка EAvaPlaybackStatus::Unloading
24     Возвращает true
25   Ветка EAvaPlaybackStatus::Error
26   Ветка default
27     Возвращает false
```

<a id="sym-837203"></a>

## UE::AvaRundownPageLoadingManager::Private::IsError

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 31 · function

```
bool UE::AvaRundownPageLoadingManager::Private::IsError(EAvaPlaybackStatus InStatus)
```

Результат определяет оператор == для левого операнда InStatus и правого операнда EAvaPlaybackStatus::Error.

AST · строки 31–34

```
33 Возвращает InStatus == EAvaPlaybackStatus::Error
```

<a id="sym-837204"></a>

## UE::AvaRundownPageLoadingManager::Private::IsLoading

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 36 · function

```
bool UE::AvaRundownPageLoadingManager::Private::IsLoading(EAvaPlaybackStatus InStatus)
```

Результат определяет оператор == для левого операнда InStatus и правого операнда EAvaPlaybackStatus::Loading.

AST · строки 36–39

```
38 Возвращает InStatus == EAvaPlaybackStatus::Loading
```

<a id="sym-837205"></a>

## FAvaRundownPageLoadingManager::FAvaRundownPageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 42 · function

```
FAvaRundownPageLoadingManager::FAvaRundownPageLoadingManager(UAvaRundown * InRundown)
```

AST · строки 42–54

```
43 Инициализирует — : Rundown(InRundown)
45 Вызывает PendingRequestSet.Reserve(32)
46 Вызывает LoadingInstances.Reserve(4)
48 Если (Rundown)
50   Вызывает Rundown->GetPlaybackManager().OnPlaybackInstanceStatusChanged.AddRaw(this, &FAvaRundownPageLoadingManager::HandlePlaybackInstanceStatusChanged)
51   Вызывает Rundown->GetPlaybackManager().OnBeginTick.AddRaw(this, &FAvaRundownPageLoadingManager::HandlePlaybackManagerBeginTick)
52   Записывает в PlaybackManagerWeak значение Rundown->GetPlaybackManager().AsShared()
```

<a id="sym-837206"></a>

## FAvaRundownPageLoadingManager::~FAvaRundownPageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 56 · function

```
FAvaRundownPageLoadingManager::~FAvaRundownPageLoadingManager()
```

AST · строки 56–63

```
58 Если (const TSharedPtr<FAvaPlaybackManager> PlaybackManager = PlaybackManagerWeak.Pin())
60   Вызывает PlaybackManager->OnPlaybackInstanceStatusChanged.RemoveAll(this)
61   Вызывает PlaybackManager->OnBeginTick.RemoveAll(this)
```

<a id="sym-837207"></a>

## FAvaRundownPageLoadingManager::RequestLoadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 65 · function

```
bool FAvaRundownPageLoadingManager::RequestLoadPage(int32 InPageId,bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 65–101

```
67 Объявляет — using namespace UE::AvaRundownPageLoadingManager::Private;
69 Если (!Rundown)
71   Возвращает false
74 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(InPageId);
75 Если (!Page.IsValidPage())
77   Возвращает false
80 Если (LoadingInstances.Num() < MaxLoadingInstances)
82   Возвращает RequestLoadPageInternal(Page, bInIsPreview, InPreviewChannelName)
85 Объявляет — const FPageLoadRequest Request = {InPageId, bInIsPreview, InPreviewChannelName};
89 Если (!PendingRequestSet.Contains(Request))
91   Вызывает PendingRequestQueue.Enqueue(Request)
92   Вызывает PendingRequestSet.Add(Request)
94 Иначе
96   Вызывает UE_LOGF(LogAvaRundown, Warning, "Page Loading Manager: Request for page id \"%d\" type: \"%ls\" Channel \"%ls\" is already in the queue.", InPageId, bInIsPreview ? TEXT("Preview") : TEXT("Program"), *InPreviewChannelName.ToString())
100 Возвращает true
```

<a id="sym-837208"></a>

## FAvaRundownPageLoadingManager::RequestLoadPageInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 103 · function

```
bool FAvaRundownPageLoadingManager::RequestLoadPageInternal(const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 103–141

```
105 Объявляет — using namespace UE::AvaRundownPageLoadingManager::Private;
107 Объявляет — const TArray<UAvaRundown::FLoadedInstanceInfo> LoadedInstances = Rundown->LoadPage(InPage.GetPageId(), bInIsPreview, InPreviewChannelName);
109 Если (LoadedInstances.IsEmpty())
111   Возвращает false
114 Перебор — for (const UAvaRundown::FLoadedInstanceInfo& LoadedInstance : LoadedInstances)
116   Объявляет — FInstanceInfo InstanceInfo;
117   Записывает в InstanceInfo.InstanceId значение LoadedInstance.InstanceId
118   Записывает в InstanceInfo.ChannelName значение bInIsPreview ? InPreviewChannelName.ToString() : InPage.GetChannelName().ToString()
119   Записывает в InstanceInfo.AssetPath значение LoadedInstance.AssetPath
122   Объявляет — const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindInstance(InstanceInfo);
124   Если (!PlaybackInstance || IsError(PlaybackInstance->GetStatus()))
126     Переходит к следующей итерации — continue;
130   Если (!IsLoaded(PlaybackInstance->GetStatus()))
133     Записывает в InstanceInfo.Status значение PlaybackInstance->GetStatus()
135     Записывает в InstanceInfo.SubmitTime значение FDateTime::UtcNow()
136     Вызывает LoadingInstances.Add(InstanceInfo)
140 Возвращает !LoadedInstances.IsEmpty()
```

<a id="sym-837209"></a>

## FAvaRundownPageLoadingManager::HandlePlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 143 · function

```
void FAvaRundownPageLoadingManager::HandlePlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

AST · строки 143–157

```
145 Объявляет — using namespace UE::AvaRundownPageLoadingManager::Private;
146 Цикл — for (TArray<FInstanceInfo>::TIterator InstanceIterator = LoadingInstances.CreateIterator(); InstanceIterator; ++InstanceIterator )
148   Объявляет — FInstanceInfo& InstanceInfo = *InstanceIterator;
149   Если (InstanceInfo.InstanceId == InPlaybackInstance.GetInstanceId())
151     Если (IsError(InPlaybackInstance.GetStatus()) || IsLoaded(InPlaybackInstance.GetStatus()))
153       Вызывает InstanceIterator.RemoveCurrent()
```

<a id="sym-837210"></a>

## FAvaRundownPageLoadingManager::HandlePlaybackManagerBeginTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 159 · function

```
void FAvaRundownPageLoadingManager::HandlePlaybackManagerBeginTick(float InDeltaSeconds)
```

AST · строки 159–244

```
161 Объявляет — using namespace UE::AvaRundownPageLoadingManager::Private;
163 Объявляет — const FDateTime CurrentTime = FDateTime::UtcNow();
164 Объявляет — const FTimespan TimeoutSpan = FTimespan::FromSeconds(2);
167 Цикл — for (TArray<FInstanceInfo>::TIterator InstanceIterator = LoadingInstances.CreateIterator(); InstanceIterator; ++InstanceIterator )
169   Объявляет — FInstanceInfo& InstanceInfo = *InstanceIterator;
170   Объявляет — const TSharedPtr<FAvaPlaybackInstance> PlaybackInstance = FindInstance(InstanceInfo);
172   Если (!PlaybackInstance)
174     Вызывает UE_LOGF(LogAvaRundown, Error, "Page Loading Manager: Failed to find playback instance Id \"%ls\" Path \"%ls\" Channel \"%ls\".", *InstanceInfo.InstanceId.ToString(), *InstanceInfo.AssetPath.ToString(), *InstanceInfo.ChannelName)
178     Вызывает InstanceIterator.RemoveCurrent()
179     Переходит к следующей итерации — continue;
182   Если (IsError(PlaybackInstance->GetStatus()))
184     Вызывает UE_LOGF(LogAvaRundown, Error, "Page Loading Manager: Failed to load playback instance Id \"%ls\" Path \"%ls\" Channel \"%ls\".", *InstanceInfo.InstanceId.ToString(), *InstanceInfo.AssetPath.ToString(), *InstanceInfo.ChannelName)
187     Вызывает InstanceIterator.RemoveCurrent()
188     Переходит к следующей итерации — continue;
192   Если (IsLoaded(PlaybackInstance->GetStatus()))
194     Вызывает InstanceIterator.RemoveCurrent()
195     Переходит к следующей итерации — continue;
202   Если (IsLoading(InstanceInfo.Status) && !IsLoading(PlaybackInstance->GetStatus()))
204     Вызывает UE_LOGF(LogAvaRundown, Warning, "Page Loading Manager: Playback instance Id \"%ls\" Path \"%ls\" Channel \"%ls\" stopped loading.", *InstanceInfo.InstanceId.ToString(), *InstanceInfo.AssetPath.ToString(), *InstanceInfo.ChannelName)
208     Вызывает InstanceIterator.RemoveCurrent()
209     Переходит к следующей итерации — continue;
215   Если (CurrentTime - InstanceInfo.SubmitTime > TimeoutSpan)
217     Вызывает UE_LOGF(LogAvaRundown, Warning, "Page Loading Manager: Playback instance Id \"%ls\" Path \"%ls\" Channel \"%ls\" loading request timed out.", *InstanceInfo.InstanceId.ToString(), *InstanceInfo.AssetPath.ToString(), *InstanceInfo.ChannelName)
220     Вызывает InstanceIterator.RemoveCurrent()
225   Записывает в InstanceInfo.Status значение PlaybackInstance->GetStatus()
228 Если (Rundown)
230   Цикл с условием — while (LoadingInstances.Num() < MaxLoadingInstances && !PendingRequestQueue.IsEmpty())
232     Объявляет — FPageLoadRequest Request;
233     Если (PendingRequestQueue.Dequeue(Request))
235       Вызывает PendingRequestSet.Remove(Request)
236       Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(Request.PageId);
237       Если (Page.IsValidPage())
239         Вызывает RequestLoadPageInternal(Page, Request.bIsPreview, Request.PreviewChannelName)
```

<a id="sym-837211"></a>

## FAvaRundownPageLoadingManager::FindInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.cpp, строка 246 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaRundownPageLoadingManager::FindInstance(const FInstanceInfo & InInstanceInfo) const
```

AST · строки 246–253

```
248 Если (Rundown)
250   Возвращает Rundown->GetPlaybackManager().FindPlaybackInstance(InInstanceInfo.InstanceId, InInstanceInfo.AssetPath, InInstanceInfo.ChannelName)
252 Возвращает nullptr
```

<a id="sym-837212"></a>

## FAvaRundownPageLoadingManager::FAvaRundownPageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 21 · prototype

```
FAvaRundownPageLoadingManager::FAvaRundownPageLoadingManager(UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0838.md#sym-837205)

<a id="sym-837213"></a>

## FAvaRundownPageLoadingManager::RequestLoadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 25 · prototype

```
bool FAvaRundownPageLoadingManager::RequestLoadPage(int32 InPageId,bool bInIsPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837207)

Комментарий исходника

```
~ Begin IAvaRundownPageLoadingManager
```

<a id="sym-837214"></a>

## FAvaRundownPageLoadingManager::RequestLoadPageInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 29 · prototype

```
bool FAvaRundownPageLoadingManager::RequestLoadPageInternal(const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837208)

<a id="sym-837215"></a>

## FAvaRundownPageLoadingManager::HandlePlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 31 · prototype

```
void FAvaRundownPageLoadingManager::HandlePlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0838.md#sym-837209)

<a id="sym-837216"></a>

## FAvaRundownPageLoadingManager::HandlePlaybackManagerBeginTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 32 · prototype

```
void FAvaRundownPageLoadingManager::HandlePlaybackManagerBeginTick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0838.md#sym-837210)

<a id="sym-837217"></a>

## FAvaRundownPageLoadingManager::FindInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 35 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaRundownPageLoadingManager::FindInstance(const FInstanceInfo & InInstanceInfo) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837211)

<a id="sym-837218"></a>

## FAvaRundownPageLoadingManager::FPageLoadRequest::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 47 · function

```
bool FAvaRundownPageLoadingManager::FPageLoadRequest::operator ==(FPageLoadRequest const & Other) const
```

AST · строки 47–50

```
49 Возвращает PageId == Other.PageId && bIsPreview == Other.bIsPreview && PreviewChannelName == Other.PreviewChannelName
```

<a id="sym-837219"></a>

## FAvaRundownPageLoadingManager::GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPageLoadingManager.h, строка 52 · function

```
uint32 FAvaRundownPageLoadingManager::GetTypeHash(FPageLoadRequest const & This)
```

AST · строки 52–59

```
54 Объявляет — uint32 Hash = 0;
55 Записывает в Hash значение HashCombine(Hash, GetTypeHash(This.PageId))
56 Записывает в Hash значение HashCombine(Hash, GetTypeHash(This.PreviewChannelName))
57 Записывает в Hash значение HashCombine(Hash, GetTypeHash(This.bIsPreview))
58 Возвращает Hash
```

<a id="sym-837220"></a>

## UE::AvaMedia::Rundown::PagePlayer::Private::PushCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 14 · function

```
void UE::AvaMedia::Rundown::PagePlayer::Private::PushCameraCut(UAvaPlaybackGraph * InPlaybackObject,const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const FString & InChannelName)
```

AST · строки 14–19

```
17 Вызывает InPlaybackObject->PushAnimationCommand(InPage.GetAssetPath(InRundown), InChannelName, EAvaPlaybackAnimAction::CameraCut, FAvaPlaybackAnimPlaySettings())
```

<a id="sym-837221"></a>

## UAvaRundownPlaybackInstancePlayer::UAvaRundownPlaybackInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 22 · prototype

```
UAvaRundownPlaybackInstancePlayer::UAvaRundownPlaybackInstancePlayer()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837222"></a>

## UAvaRundownPlaybackInstancePlayer::~UAvaRundownPlaybackInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 23 · prototype

```
UAvaRundownPlaybackInstancePlayer::~UAvaRundownPlaybackInstancePlayer()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837223"></a>

## UAvaRundownPlaybackInstancePlayer::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 25 · function

```
bool UAvaRundownPlaybackInstancePlayer::Load(const UAvaRundownPagePlayer & InPagePlayer,const UAvaRundown * InRundown,const FAvaRundownPage & InPage,int32 InSubPageIndex,const FGuid & InInstanceId)
```

AST · строки 25–63

```
27 Записывает в SourceAssetPath значение InPage.GetAssetPath(InRundown, InSubPageIndex)
28 Записывает в TransitionLayer значение InPage.GetTransitionLayer(InRundown, InSubPageIndex)
31 Объявляет — FString LoadOptions;
32 Объявляет — FAvaRundownPageCommandContext PageCommandContext = {*InRundown, InPage, InPagePlayer.ChannelFName};
34 Вызывает InPage.ForEachInstancedCommands( [&PageCommandContext, &LoadOptions](const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage) { InCommand.ExecuteOnLoad(PageCommandContext, LoadOptions); }, InRundown, /*bInDirectOnly*/ false)
41 Объявляет — FAvaPlaybackManager& Manager = InRundown->GetPlaybackManager();
42 Записывает в PlaybackInstance значение Manager.AcquireOrLoadPlaybackInstance(SourceAssetPath, InPagePlayer.ChannelName, LoadOptions)
43 Записывает в Playback значение PlaybackInstance ? PlaybackInstance->GetPlayback() : nullptr
46 Если (InInstanceId.IsValid())
48   Вызывает PlaybackInstance->SetInstanceId(InInstanceId)
52 Если (PlaybackInstance)
54   Вызывает UAvaRundownPagePlayer::SetInstanceUserDataFromPage(*PlaybackInstance, InPage)
57 Если (Playback && InPagePlayer.bIsPreview)
59   Вызывает Playback->SetPreviewChannelName(InPagePlayer.ChannelFName)
62 Возвращает IsLoaded()
```

<a id="sym-837224"></a>

## UAvaRundownPlaybackInstancePlayer::Load::__anon6a245ffd0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 36 · function

```
UAvaRundownPlaybackInstancePlayer::Load::__anon6a245ffd0102(const FAvaRundownPageCommand& InCommand, const FAvaRundownPage& InPage)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&PageCommandContext, &LoadOptions]
37 Вызывает InCommand.ExecuteOnLoad(PageCommandContext, LoadOptions)
```

<a id="sym-837225"></a>

## UAvaRundownPlaybackInstancePlayer::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 65 · function

```
bool UAvaRundownPlaybackInstancePlayer::IsLoaded() const
```

Результат определяет оператор != для левого операнда Playback и правого операнда nullptr.

AST · строки 65–68

```
67 Возвращает Playback != nullptr
```

<a id="sym-837226"></a>

## UAvaRundownPlaybackInstancePlayer::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 70 · function

```
void UAvaRundownPlaybackInstancePlayer::Play(const UAvaRundownPagePlayer & InPagePlayer,const UAvaRundown * InRundown,EAvaRundownPagePlayType InPlayType)
```

AST · строки 70–94

```
72 Объявляет — using namespace UE::AvaMedia::Rundown::PagePlayer::Private;
74 Если (!Playback || !InRundown)
76   Завершает вызов без значения
79 Объявляет — const bool bPlaybackObjectWasPlaying = Playback->IsPlaying();
81 Если (!Playback->IsPlaying())
83   Вызывает Playback->Play()
86 Если (bPlaybackObjectWasPlaying)
88   Объявляет — const FAvaRundownPage& Page = InRundown->GetPage(InPagePlayer.PageId);
89   Если (Page.IsValidPage())
91     Вызывает PushCameraCut(Playback, InRundown, Page, InPagePlayer.ChannelName)
```

<a id="sym-837227"></a>

## UAvaRundownPlaybackInstancePlayer::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 96 · function

```
bool UAvaRundownPlaybackInstancePlayer::IsPlaying() const
```

AST · строки 96–99

```
98 Возвращает Playback != nullptr && Playback->IsPlaying()
```

<a id="sym-837228"></a>

## UAvaRundownPlaybackInstancePlayer::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 101 · function

```
bool UAvaRundownPlaybackInstancePlayer::Continue(const FString & InChannelName)
```

AST · строки 101–111

```
103 Если (Playback && Playback->IsPlaying())
106   Объявляет — const FAvaPlaybackAnimPlaySettings AnimSettings;
107   Вызывает Playback->PushAnimationCommand(SourceAssetPath, InChannelName, EAvaPlaybackAnimAction::Continue, AnimSettings)
108   Возвращает true
110 Возвращает false
```

<a id="sym-837229"></a>

## UAvaRundownPlaybackInstancePlayer::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 113 · function

```
bool UAvaRundownPlaybackInstancePlayer::Stop()
```

AST · строки 113–143

```
115 Объявляет — const bool bUnload = !UAvaMediaSettings::Get().bKeepPagesLoaded;
116 Объявляет — bool bWasStopped = false;
118 Если (Playback && Playback->IsPlaying())
121   Объявляет — const EAvaPlaybackStopOptions PlaybackStopOptions = bUnload ? EAvaPlaybackStopOptions::Default | EAvaPlaybackStopOptions::Unload : EAvaPlaybackStopOptions::Default;
123   Вызывает Playback->Stop(PlaybackStopOptions)
124   Записывает в bWasStopped значение true
127 Если (PlaybackInstance)
130   Если (bUnload)
132     Вызывает PlaybackInstance->Unload()
134   Иначе
136     Вызывает PlaybackInstance->Recycle()
140 Записывает в Playback значение nullptr
141 Вызывает PlaybackInstance.Reset()
142 Возвращает bWasStopped
```

<a id="sym-837230"></a>

## UAvaRundownPlaybackInstancePlayer::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 145 · function

```
bool UAvaRundownPlaybackInstancePlayer::HasPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 145–148

```
147 Возвращает Playback && Playback->HasPlayable(InPlayable)
```

<a id="sym-837231"></a>

## UAvaRundownPlaybackInstancePlayer::GetFirstPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 150 · function

```
UAvaPlayable * UAvaRundownPlaybackInstancePlayer::GetFirstPlayable() const
```

AST · строки 150–153

```
152 Возвращает Playback ? Playback->GetFirstPlayable() : nullptr
```

<a id="sym-837232"></a>

## UAvaRundownPlaybackInstancePlayer::GetPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 155 · function

```
UAvaRundownPagePlayer * UAvaRundownPlaybackInstancePlayer::GetPagePlayer() const
```

Возвращает результат ParentPagePlayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает ParentPagePlayer.Get()
```

<a id="sym-837233"></a>

## UAvaRundownPlaybackInstancePlayer::SetPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 160 · function

```
void UAvaRundownPlaybackInstancePlayer::SetPagePlayer(UAvaRundownPagePlayer * InPagePlayer)
```

Выполняет присваивание ParentPagePlayer из InPagePlayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в ParentPagePlayer значение InPagePlayer
```

<a id="sym-837234"></a>

## UAvaRundownPagePlayer::UAvaRundownPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 165 · function

```
UAvaRundownPagePlayer::UAvaRundownPagePlayer()
```

AST · строки 165–168

```
167 Вызывает UAvaPlayable::OnSequenceEvent().AddUObject(this, &UAvaRundownPagePlayer::HandleOnPlayableSequenceEvent)
```

<a id="sym-837235"></a>

## UAvaRundownPagePlayer::~UAvaRundownPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 170 · function

```
UAvaRundownPagePlayer::~UAvaRundownPagePlayer()
```

AST · строки 170–173

```
172 Вызывает UAvaPlayable::OnSequenceEvent().RemoveAll(this)
```

<a id="sym-837236"></a>

## UAvaRundownPagePlayer::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 175 · function

```
bool UAvaRundownPagePlayer::Initialize(UAvaRundown * InRundown,const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannel)
```

AST · строки 175–197

```
177 Если (!InRundown)
179   Вызывает UE_LOGF(LogAvaRundown, Error, "UAvaRundownPagePlayer::Initialize: Invalid rundown.")
180   Возвращает false
183 Если (!InPage.IsValidPage())
185   Вызывает UE_LOGF(LogAvaRundown, Error, "UAvaRundownPagePlayer::Initialize: Invalid page.")
186   Возвращает false
189 Вызывает checkf(InstancePlayers.IsEmpty(), TEXT("Can't initialize a page player if already loaded or playing."))
191 Записывает в RundownWeak значение InRundown
192 Записывает в PageId значение InPage.GetPageId()
193 Записывает в bIsPreview значение bInIsPreview
194 Записывает в ChannelFName значение bIsPreview ? InPreviewChannel : InPage.GetChannelName()
195 Записывает в ChannelName значение ChannelFName.ToString()
196 Возвращает true
```

<a id="sym-837237"></a>

## UAvaRundownPagePlayer::InitializeAndLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 199 · function

```
bool UAvaRundownPagePlayer::InitializeAndLoad(UAvaRundown * InRundown,const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannel)
```

AST · строки 199–212

```
201 Если (!Initialize(InRundown, InPage, bInIsPreview, InPreviewChannel))
203   Возвращает false
206 Объявляет — const int32 NumTemplates = InPage.GetNumTemplates(InRundown);
207 Цикл — for (int32 SubPageIndex = 0; SubPageIndex < NumTemplates; ++SubPageIndex)
209   Вызывает CreateAndLoadInstancePlayer(InRundown, InPage, SubPageIndex, FGuid())
211 Возвращает InstancePlayers.Num() > 0
```

<a id="sym-837238"></a>

## UAvaRundownPagePlayer::LoadInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 214 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::LoadInstancePlayer(int32 InSubPageIndex,const FGuid & InInstanceId)
```

AST · строки 214–231

```
216 Объявляет — UAvaRundown* Rundown = RundownWeak.Get();
217 Если (!Rundown)
219   Вызывает UE_LOGF(LogAvaRundown, Error, "UAvaRundownPagePlayer::LoadSubPage: Rundown is no longuer valid.")
220   Возвращает nullptr
223 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
224 Если (!Page.IsValidPage())
226   Вызывает UE_LOGF(LogAvaRundown, Error, "UAvaRundownPagePlayer::LoadSubPage: Invalid pageId %d.", PageId)
227   Возвращает nullptr
230 Возвращает CreateAndLoadInstancePlayer(Rundown, Page, InSubPageIndex, InInstanceId)
```

<a id="sym-837239"></a>

## UAvaRundownPagePlayer::AddInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 233 · function

```
void UAvaRundownPagePlayer::AddInstancePlayer(UAvaRundownPlaybackInstancePlayer * InExistingInstancePlayer)
```

AST · строки 233–243

```
236 Если (UAvaRundownPagePlayer* PreviousPagePlayer = InExistingInstancePlayer->GetPagePlayer())
238   Вызывает PreviousPagePlayer->RemoveInstancePlayer(InExistingInstancePlayer)
241 Вызывает InstancePlayers.Add(InExistingInstancePlayer)
242 Вызывает InExistingInstancePlayer->SetPagePlayer(this)
```

<a id="sym-837240"></a>

## UAvaRundownPagePlayer::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 245 · function

```
bool UAvaRundownPagePlayer::IsLoaded() const
```

AST · строки 245–255

```
247 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
249   Если (InstancePlayer && InstancePlayer->IsLoaded())
251     Возвращает true
254 Возвращает false
```

<a id="sym-837241"></a>

## UAvaRundownPagePlayer::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 257 · function

```
bool UAvaRundownPagePlayer::Play(EAvaRundownPagePlayType InPlayType)
```

AST · строки 257–273

```
259 Объявляет — const UAvaRundown* Rundown = RundownWeak.Get();
260 Если (!Rundown)
262   Возвращает false
265 Объявляет — bool bIsPlaying = false;
266 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
268   Вызывает InstancePlayer->Play(*this, Rundown, InPlayType)
269   Обновляет bIsPlaying операцией |= с InstancePlayer->IsPlaying()
272 Возвращает bIsPlaying
```

<a id="sym-837242"></a>

## UAvaRundownPagePlayer::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 275 · function

```
bool UAvaRundownPagePlayer::IsPlaying() const
```

AST · строки 275–285

```
277 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
279   Если (InstancePlayer && InstancePlayer->IsPlaying())
281     Возвращает true
284 Возвращает false
```

<a id="sym-837243"></a>

## UAvaRundownPagePlayer::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 287 · function

```
bool UAvaRundownPagePlayer::Continue()
```

AST · строки 287–295

```
289 Объявляет — bool bSuccess = false;
290 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
292   Обновляет bSuccess операцией |= с InstancePlayer->Continue(ChannelName)
294 Возвращает bSuccess
```

<a id="sym-837244"></a>

## UAvaRundownPagePlayer::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 297 · function

```
bool UAvaRundownPagePlayer::Stop()
```

AST · строки 297–309

```
299 Объявляет — bool bSuccess = false;
300 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
302   Обновляет bSuccess операцией |= с InstancePlayer->Stop()
304 Если (RundownWeak.IsValid())
306   Вызывает RundownWeak->NotifyPageStopped(PageId)
308 Возвращает bSuccess
```

<a id="sym-837245"></a>

## UAvaRundownPagePlayer::GetPageIdFromInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 311 · function

```
int32 UAvaRundownPagePlayer::GetPageIdFromInstanceUserData(const FString & InUserData)
```

AST · строки 311–319

```
313 Объявляет — FString PageIdString;
314 Если (FParse::Value(*InUserData, TEXT("PageId="), PageIdString))
316   Возвращает FCString::Atoi(*PageIdString)
318 Возвращает FAvaRundownPage::InvalidPageId
```

<a id="sym-837246"></a>

## UAvaRundownPagePlayer::SetInstanceUserDataFromPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 321 · function

```
void UAvaRundownPagePlayer::SetInstanceUserDataFromPage(FAvaPlaybackInstance & InPlaybackInstance,const FAvaRundownPage & InPage)
```

AST · строки 321–324

```
323 Вызывает InPlaybackInstance.SetInstanceUserData(FString::Printf(TEXT("PageId=%d"), InPage.GetPageId()))
```

<a id="sym-837247"></a>

## UAvaRundownPagePlayer::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 326 · function

```
bool UAvaRundownPagePlayer::HasPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 326–336

```
328 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
330   Если (InstancePlayer->HasPlayable(InPlayable))
332     Возвращает true
335 Возвращает false
```

<a id="sym-837248"></a>

## UAvaRundownPagePlayer::FindInstancePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 338 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::FindInstancePlayerForPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 338–348

```
340 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
342   Если (InstancePlayer && InstancePlayer->HasPlayable(InPlayable))
344     Возвращает InstancePlayer
347 Возвращает nullptr
```

<a id="sym-837249"></a>

## UAvaRundownPagePlayer::FindInstancePlayerByInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 350 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::FindInstancePlayerByInstanceId(const FGuid & InInstanceId) const
```

AST · строки 350–360

```
352 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
354   Если (InstancePlayer && InstancePlayer->GetPlaybackInstanceId() == InInstanceId)
356     Возвращает InstancePlayer
359 Возвращает nullptr
```

<a id="sym-837250"></a>

## UAvaRundownPagePlayer::FindInstancePlayerByAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 362 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::FindInstancePlayerByAssetPath(const FSoftObjectPath & InAssetPath) const
```

AST · строки 362–372

```
364 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
366   Если (InstancePlayer && InstancePlayer->SourceAssetPath == InAssetPath)
368     Возвращает InstancePlayer
371 Возвращает nullptr
```

<a id="sym-837251"></a>

## UAvaRundownPagePlayer::CreateAndLoadInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 374 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::CreateAndLoadInstancePlayer(UAvaRundown * InRundown,const FAvaRundownPage & InPage,int32 InSubPageIndex,const FGuid & InInstanceId)
```

AST · строки 374–385

```
376 Объявляет — UAvaRundownPlaybackInstancePlayer* InstancePlayer = NewObject<UAvaRundownPlaybackInstancePlayer>(InRundown);
377 Если (InstancePlayer->Load(*this, InRundown, InPage, InSubPageIndex, InInstanceId))
379   Вызывает InstancePlayer->SetPagePlayer(this)
380   Вызывает InstancePlayers.Add(InstancePlayer)
381   Возвращает InstancePlayer
384 Возвращает nullptr
```

<a id="sym-837252"></a>

## UAvaRundownPagePlayer::RemoveInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 387 · function

```
void UAvaRundownPagePlayer::RemoveInstancePlayer(UAvaRundownPlaybackInstancePlayer * InInstancePlayer)
```

Передаёт управление InstancePlayers.Remove с аргументами InInstancePlayer. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает InstancePlayers.Remove(InInstancePlayer)
```

<a id="sym-837253"></a>

## UAvaRundownPagePlayer::HandleOnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPagePlayer.cpp, строка 392 · function

```
void UAvaRundownPagePlayer::HandleOnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InEventType)
```

AST · строки 392–420

```
395 Если (!HasPlayable(InPlayable))
397   Завершает вызов без значения
401 Если (RundownWeak.IsValid())
403   Объявляет — using namespace UE::AvaPlayback::Utils;
404   Если (InEventType == EAvaPlayableSequenceEventType::Started)
406     Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Rundown Page %d (playable %ls): Sequence Started \"%ls\".", *GetBriefFrameInfo(), PageId, *InPlayable->GetInstanceId().ToString(), *InSequenceLabel.ToString())
411   Если (InEventType == EAvaPlayableSequenceEventType::Finished)
413     Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Rundown Page %d (playable %ls): Sequence Finished \"%ls\".", *GetBriefFrameInfo(), PageId, *InPlayable->GetInstanceId().ToString(), *InSequenceLabel.ToString())
417     Вызывает RundownWeak->NotifyPageSequenceFinished(PageId)
```

<a id="sym-837254"></a>

## FAvaRundownPlaybackClientWatcher::FAvaRundownPlaybackClientWatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.cpp, строка 12 · function

```
FAvaRundownPlaybackClientWatcher::FAvaRundownPlaybackClientWatcher(UAvaRundown * InRundown)
```

AST · строки 12–18

```
13 Инициализирует — : Rundown(InRundown)
15 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
16 Вызывает GetOnPlaybackStatusChanged().AddRaw(this, &FAvaRundownPlaybackClientWatcher::HandlePlaybackStatusChanged)
```

<a id="sym-837255"></a>

## FAvaRundownPlaybackClientWatcher::~FAvaRundownPlaybackClientWatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.cpp, строка 19 · function

```
FAvaRundownPlaybackClientWatcher::~FAvaRundownPlaybackClientWatcher()
```

AST · строки 19–23

```
21 Объявляет — using namespace UE::AvaPlaybackClient::Delegates;
22 Вызывает GetOnPlaybackStatusChanged().RemoveAll(this)
```

<a id="sym-837256"></a>

## FAvaRundownPlaybackClientWatcher::TryRestorePlaySubPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.cpp, строка 25 · function

```
void FAvaRundownPlaybackClientWatcher::TryRestorePlaySubPage(int InPageId,const UE::AvaPlaybackClient::Delegates::FPlaybackStatusChangedArgs & InEventArgs) const
```

AST · строки 25–62

```
27 Объявляет — using namespace UE::AvaPlayback::Utils;
31 Объявляет — const FName ChannelFName(InEventArgs.ChannelName);
34 Если (UAvaBroadcast::Get().GetChannelIndex(ChannelFName) == INDEX_NONE)
36   Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Received a playback object on channel \"%ls\" which doesn't exist locally. Playback Server should be reset.", *GetBriefFrameInfo(), *InEventArgs.ChannelName)
39   Завершает вызов без значения
42 Объявляет — const bool bIsPreview = UAvaBroadcast::Get().GetChannelType(ChannelFName) == EAvaBroadcastChannelType::Preview ? true : false;
44 Объявляет — const FAvaRundownPage& PageToRestore = Rundown->GetPage(InPageId);
46 Объявляет — const int32 SubPageIndex = PageToRestore.GetAssetPaths(Rundown).Find(InEventArgs.AssetPath);
48 Если (SubPageIndex == INDEX_NONE)
50   Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Asset mismatch (expected (any of): \"%ls\", received: \"%ls\") for restoring page %d. Playback Server should be reset.", *GetBriefFrameInfo(), *FString::JoinBy(PageToRestore.GetAssetPaths(Rundown), TEXT(","), [](const FSoftObjectPath& Path){ return Path.ToString();}), *InEventArgs.AssetPath.ToString(), InPageId)
55   Завершает вызов без значения
58 Если (!Rundown->RestorePlaySubPage(InPageId, SubPageIndex, InEventArgs.InstanceId, bIsPreview, ChannelFName))
60   Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Failed to restore page %d. Playback Server should be reset.", *GetBriefFrameInfo(), InPageId)
```

<a id="sym-837257"></a>

## FAvaRundownPlaybackClientWatcher::TryRestorePlaySubPage::__anon1a61f1e70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.cpp, строка 53 · function

```
FAvaRundownPlaybackClientWatcher::TryRestorePlaySubPage::__anon1a61f1e70102(const FSoftObjectPath& Path)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает Path.ToString()
```

<a id="sym-837258"></a>

## FAvaRundownPlaybackClientWatcher::HandlePlaybackStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.cpp, строка 64 · function

```
void FAvaRundownPlaybackClientWatcher::HandlePlaybackStatusChanged(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackStatusChangedArgs & InEventArgs)
```

AST · строки 64–159

```
67 Если (!Rundown)
69   Завершает вызов без значения
72 Объявляет — static const TArray<EAvaPlaybackStatus> RunningStates = { //EAvaPlaybackStatus::Starting, // Starting is not reliable, it may also mean "loading". FIXME. EAvaPlaybackStatus::Started };
79 Объявляет — const bool bWasRunning = IsAnyOf(InEventArgs.PrevStatus, RunningStates);
80 Объявляет — const bool bIsRunning = IsAnyOf(InEventArgs.NewStatus, RunningStates);
85 Если (bWasRunning && !bIsRunning)
87   Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Playback Client Watcher: Detected asset stopping Id:%ls from Server \"%ls\".", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *InEventArgs.InstanceId.ToString(), *InEventArgs.ServerName)
91   Перебор — for (UAvaRundownPagePlayer* PagePlayer : Rundown->PagePlayers)
94     Если (PagePlayer && PagePlayer->ChannelName == InEventArgs.ChannelName)
96       Если (UAvaRundownPlaybackInstancePlayer* InstancePlayer = PagePlayer->FindInstancePlayerByInstanceId(InEventArgs.InstanceId))
98         Если (InstancePlayer->SourceAssetPath != InEventArgs.AssetPath)
100           Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Playback Client Watcher: Instance Id:%ls asset path mismatch in page player %d.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *InEventArgs.InstanceId.ToString(), PagePlayer->PageId)
102           Переходит к следующей итерации — continue;
105         Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Playback Client Watcher: Stopping Instance Id:%ls in page player %d.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *InEventArgs.InstanceId.ToString(), PagePlayer->PageId)
108         Вызывает InstancePlayer->Stop()
112       Если (!PagePlayer->IsPlaying())
114         Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Playback Client Watcher: Stopping Page player %d, no more instances playing.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), PagePlayer->PageId)
117         Вызывает PagePlayer->Stop()
122   Вызывает Rundown->RemoveStoppedPagePlayers()
126 Если (bIsRunning)
129   Объявляет — const FString* RemoteUserData = InPlaybackClient.GetRemotePlaybackUserData(InEventArgs.InstanceId, InEventArgs.AssetPath, InEventArgs.ChannelName, InEventArgs.ServerName);
133   Если (!RemoteUserData)
135     Вызывает InPlaybackClient.RequestPlayback(InEventArgs.InstanceId, InEventArgs.AssetPath, InEventArgs.ChannelName, EAvaPlaybackAction::GetUserData)
137   Иначе
139     Объявляет — const TSharedPtr<FAvaPlaybackInstance> LocalPlaybackInstance = IAvaMediaModule::Get().GetLocalPlaybackManager().FindPlaybackInstance(InEventArgs.InstanceId, InEventArgs.AssetPath, InEventArgs.ChannelName);
140     Если (LocalPlaybackInstance && LocalPlaybackInstance->GetInstanceUserData() != *RemoteUserData)
142       Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Playback Client Watcher: Playback Instance Id:%ls on server \"%ls\": user data mismatch \"%ls\", local user data: \"%ls\".", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *InEventArgs.InstanceId.ToString(), *InEventArgs.ServerName, *(*RemoteUserData), *LocalPlaybackInstance->GetInstanceUserData())
148     Объявляет — const int32 PageId = UAvaRundownPagePlayer::GetPageIdFromInstanceUserData(*RemoteUserData);
149     Если (PageId != FAvaRundownPage::InvalidPageId)
151       Объявляет — const UAvaRundownPagePlayer* PagePlayer = Rundown->FindPlayerForProgramPage(PageId);
152       Если (!PagePlayer || !PagePlayer->FindInstancePlayerByInstanceId(InEventArgs.InstanceId))
154         Вызывает TryRestorePlaySubPage(PageId, InEventArgs)
```

<a id="sym-837259"></a>

## FAvaRundownPlaybackClientWatcher::FAvaRundownPlaybackClientWatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.h, строка 21 · prototype

```
FAvaRundownPlaybackClientWatcher::FAvaRundownPlaybackClientWatcher(UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0838.md#sym-837254)

<a id="sym-837260"></a>

## FAvaRundownPlaybackClientWatcher::~FAvaRundownPlaybackClientWatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.h, строка 22 · prototype

```
FAvaRundownPlaybackClientWatcher::~FAvaRundownPlaybackClientWatcher()
```

[Разбор связанной реализации](symbols-0838.md#sym-837255)

<a id="sym-837261"></a>

## FAvaRundownPlaybackClientWatcher::TryRestorePlaySubPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.h, строка 24 · prototype

```
void FAvaRundownPlaybackClientWatcher::TryRestorePlaySubPage(int InPageId,const UE::AvaPlaybackClient::Delegates::FPlaybackStatusChangedArgs & InEventArgs) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837256)

<a id="sym-837262"></a>

## FAvaRundownPlaybackClientWatcher::IsAnyOf

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.h, строка 26 · function

```
bool FAvaRundownPlaybackClientWatcher::IsAnyOf(EAvaPlaybackStatus InStatus,const TArray<EAvaPlaybackStatus> & InStatuses)
```

AST · строки 26–36

```
28 Перебор — for (const EAvaPlaybackStatus Status : InStatuses)
30   Если (Status == InStatus)
32     Возвращает true
35 Возвращает false
```

<a id="sym-837263"></a>

## FAvaRundownPlaybackClientWatcher::HandlePlaybackStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackClientWatcher.h, строка 38 · prototype

```
void FAvaRundownPlaybackClientWatcher::HandlePlaybackStatusChanged(IAvaPlaybackClient & InPlaybackClient,const UE::AvaPlaybackClient::Delegates::FPlaybackStatusChangedArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-0838.md#sym-837258)

<a id="sym-837264"></a>

## UE::AvaRundownPlaybackUtils::Private::FilterSelectedOrPreviewingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackUtils.cpp, строка 10 · function

```
TArray<int32> UE::AvaRundownPlaybackUtils::Private::FilterSelectedOrPreviewingPages(const UAvaRundown * InRundown,const TArray<int32> & InSelectedPageIds,FName InPreviewChannelName,Predicate InPredicate)
```

AST · строки 10–21

```
12 Если (InRundown)
14   Если (InSelectedPageIds.Num())
16     Возвращает ::Invoke(InPredicate, InRundown, InSelectedPageIds)
18   Возвращает ::Invoke(InPredicate, InRundown, InRundown->GetPreviewingPageIds(InPreviewChannelName))
20 Возвращает {}
```

<a id="sym-837265"></a>

## FAvaRundownPlaybackUtils::GetPageIdToPlayNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackUtils.cpp, строка 28 · function

```
int32 FAvaRundownPlaybackUtils::GetPageIdToPlayNext(const UAvaRundown * InRundown,const FAvaRundownPageListReference & InPageListReference,bool bInPreview,FName InPreviewChannelName)
```

AST · строки 28–57

```
31 Если (InRundown && InRundown->GetPageListPlaybackContextCollection())
33   Если (const TSharedPtr<FAvaRundownPageListPlaybackContext> PlaybackContext = InRundown->GetPageListPlaybackContextCollection()->GetContext(bInPreview, InPreviewChannelName))
36     Объявляет — const bool bIsHeadPlaying = bInPreview ? InRundown->IsPagePreviewing(PlaybackContext->PlayHeadPageId) : InRundown->IsPagePlaying(PlaybackContext->PlayHeadPageId);
39     Объявляет — bool bIsCommandOnly = false;
40     Если (!bIsHeadPlaying)
42       Объявляет — const FAvaRundownPage& Page = InRundown->GetPage(PlaybackContext->PlayHeadPageId);
43       Записывает в bIsCommandOnly значение Page.HasCommands(InRundown) && !Page.HasAssets(*InRundown)
46     Если (bIsHeadPlaying || bIsCommandOnly)
48       Объявляет — const int32 NextPageId = InRundown->GetNextPage(PlaybackContext->PlayHeadPageId, InPageListReference).GetPageId();
49       Если (IsPageIdValid(NextPageId) && InRundown->CanPlayPage(NextPageId, bInPreview))
51         Возвращает NextPageId
56 Возвращает FAvaRundownPage::InvalidPageId
```

<a id="sym-837266"></a>

## FAvaRundownPlaybackUtils::GetPagesToTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackUtils.cpp, строка 59 · function

```
TArray<int32> FAvaRundownPlaybackUtils::GetPagesToTakeToProgram(const UAvaRundown * InRundown,const TArray<int32> & InSelectedPageIds,FName InPreviewChannel)
```

AST · строки 59–78

```
61 Объявляет — using namespace UE::AvaRundownPlaybackUtils::Private;
62 Объявляет — auto KeepPagesToTakeToProgram = [](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { // We can't take templates to program. Only instanced pages. // Note: CanPlayPage returns true for playing pages, so need to make sure it is not already playing. if (InRundown->CanPlayPage(PageId, false) && !InRundown->IsPagePlaying(PageId)) { OutPageIds.Add(PageId); } } return OutPageIds; };
77 Возвращает FilterSelectedOrPreviewingPages(InRundown, InSelectedPageIds, InPreviewChannel, KeepPagesToTakeToProgram)
```

<a id="sym-837267"></a>

## FAvaRundownPlaybackUtils::GetPagesToTakeToProgram::__anon1fc1408b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownPlaybackUtils.cpp, строка 63 · function

```
FAvaRundownPlaybackUtils::GetPagesToTakeToProgram::__anon1fc1408b0102(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 63–76

```
62 Захват лямбды — []
64 Объявляет — TArray<int32> OutPageIds;
65 Вызывает OutPageIds.Reserve(InPageIds.Num())
66 Перебор — for (int32 PageId : InPageIds)
70   Если (InRundown->CanPlayPage(PageId, false) && !InRundown->IsPagePlaying(PageId))
72     Вызывает OutPageIds.Add(PageId)
75 Возвращает OutPageIds
```

<a id="sym-837268"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::__anon2260e7020102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 28 · function

```
UE::AvaMedia::RundownSerializationUtils::Private::__anon2260e7020102(const FProperty* InCurrentProp, const FProperty* InParentProp)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — []
29 Объявляет — const bool bIsTransient = InCurrentProp && InCurrentProp->HasAnyPropertyFlags(CPF_Transient);
30 Возвращает !bIsTransient
```

<a id="sym-837269"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::FRundownSerializerPolicies::FRundownSerializerPolicies

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 35 · function

```
UE::AvaMedia::RundownSerializationUtils::Private::FRundownSerializerPolicies::FRundownSerializerPolicies()
```

Выполняет присваивание PropertyFilter из TransientPropertyFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в PropertyFilter значение TransientPropertyFilter
```

<a id="sym-837270"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::FRundownDeserializerPolicies::FRundownDeserializerPolicies

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 43 · function

```
UE::AvaMedia::RundownSerializationUtils::Private::FRundownDeserializerPolicies::FRundownDeserializerPolicies()
```

Выполняет присваивание PropertyFilter из TransientPropertyFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в PropertyFilter значение TransientPropertyFilter
```

<a id="sym-837271"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::GetJsonTypeName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 49 · function

```
const TCHAR * UE::AvaMedia::RundownSerializationUtils::Private::GetJsonTypeName(EJson InType)
```

AST · строки 49–62

```
51 Выбор ветви — switch (InType)
53   Ветка EJson::None
53     Возвращает TEXT("None")
54   Ветка EJson::Null
54     Возвращает TEXT("Null")
55   Ветка EJson::String
55     Возвращает TEXT("String")
56   Ветка EJson::Number
56     Возвращает TEXT("Number")
57   Ветка EJson::Boolean
57     Возвращает TEXT("Boolean")
58   Ветка EJson::Array
58     Возвращает TEXT("Array")
59   Ветка EJson::Object
59     Возвращает TEXT("Object")
60   Ветка default
60     Возвращает TEXT("Invalid")
```

<a id="sym-837272"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::SerializeToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 64 · prototype

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownSerializationUtils::Private::SerializeToJson(const UStruct * InStruct,const void * InObject)
```

[Разбор связанной реализации](symbols-0838.md#sym-837274)

<a id="sym-837273"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::ExportPropertyCallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 66 · function

```
TSharedPtr<FJsonValue> UE::AvaMedia::RundownSerializationUtils::Private::ExportPropertyCallback(FProperty * InProperty,const void * InValue)
```

AST · строки 66–86

```
68 Объявляет — TSharedPtr<FJsonValue> Result = nullptr;
70 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
72   Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
74     Объявляет — const FInstancedStruct& InstancedStruct = *static_cast<const FInstancedStruct*>(InValue);
75     Если (const TSharedPtr<FJsonObject> LoadedStruct = SerializeToJson(InstancedStruct.GetScriptStruct(), InstancedStruct.GetMemory()))
77       Объявляет — const TSharedPtr<FJsonObject> InstancedStructObj = MakeShared<FJsonObject>();
78       Объявляет — const FSoftObjectPath StructPath(InstancedStruct.GetScriptStruct());
79       Вызывает InstancedStructObj->SetField(StructPath.ToString(), MakeShared<FJsonValueObject>(LoadedStruct))
81       Записывает в Result значение MakeShared<FJsonValueObject>(InstancedStructObj)
85 Возвращает Result
```

<a id="sym-837274"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::SerializeToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 88 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownSerializationUtils::Private::SerializeToJson(const UStruct * InStruct,const void * InObject)
```

AST · строки 88–98

```
90 Объявляет — FJsonObjectConverter::CustomExportCallback CustomCB;
91 Вызывает CustomCB.BindStatic(&ExportPropertyCallback)
93 Объявляет — const TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
94 Объявляет — constexpr int64 CheckFlags = 0;
95 Объявляет — constexpr int64 SkipFlags = 0;
96 Объявляет — const bool bLoaded = FJsonObjectConverter::UStructToJsonObject(InStruct, InObject, JsonObject.ToSharedRef(), CheckFlags, SkipFlags, &CustomCB, EJsonObjectConversionFlags::SkipStandardizeCase);
97 Возвращает bLoaded ? JsonObject : nullptr
```

<a id="sym-837275"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::SerializeToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 100 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownSerializationUtils::Private::SerializeToJson(const UObject * InObject)
```

AST · строки 100–103

```
102 Возвращает SerializeToJson(InObject->GetClass(), InObject)
```

<a id="sym-837276"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::DeserializeFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 105 · prototype

```
bool UE::AvaMedia::RundownSerializationUtils::Private::DeserializeFromJson(const TSharedRef<FJsonObject> & InJsonObject,const UStruct * InStruct,void * InNativeObject,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837278)

<a id="sym-837277"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::ImportPropertyCallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 112 · function

```
bool UE::AvaMedia::RundownSerializationUtils::Private::ImportPropertyCallback(const TSharedPtr<FJsonValue> & InJsonValue,FProperty * InProperty,void * InValue)
```

AST · строки 112–185

```
114 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
116   Если (StructProperty->Struct == FInstancedStruct::StaticStruct())
118     Объявляет — constexpr bool bHandledButError = true;
120     Объявляет — FInstancedStruct& InstancedStruct = *static_cast<FInstancedStruct*>(InValue);
122     Если (InJsonValue->Type != EJson::Object)
124       Вызывает UE_LOGF(LogAvaRundown, Error, "Rundown Json Parsing FInstancedStruct Property: Json value should be of type Object, is of type: %ls", GetJsonTypeName(InJsonValue->Type))
125       Возвращает bHandledButError
129     Объявляет — const TSharedPtr<FJsonObject>* InstancedStructObject;
130     Если (InJsonValue->TryGetObject(InstancedStructObject))
132       Если ((*InstancedStructObject)->Values.IsEmpty())
134         Вызывает UE_LOGF(LogAvaRundown, Error, "Rundown Json Parsing FInstancedStruct Property: Json Object should have at least 1 field (has %d)", (*InstancedStructObject)->Values.Num())
135         Возвращает bHandledButError
138       Если ((*InstancedStructObject)->Values.Num() > 1)
140         Вызывает UE_LOGF(LogAvaRundown, Warning, "Rundown Json Parsing FInstancedStruct Property: Json Object should have only 1 field (has %d)", (*InstancedStructObject)->Values.Num())
143       Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Value : (*InstancedStructObject)->Values)
145         Если (!Value.Value.IsValid())
147           Вызывает UE_LOGF(LogAvaRundown, Error, "Rundown Json Parsing FInstancedStruct Property: Json value is invalid")
148           Переходит к следующей итерации — continue;
151         Объявляет — FSoftObjectPath ScriptPath(*Value.Key);
152         Если (const UScriptStruct* Struct = Cast<UScriptStruct>(ScriptPath.ResolveObject()))
154           Если (Value.Value->Type != EJson::Object)
156             Вызывает UE_LOGF(LogAvaRundown, Error, "Rundown Json Parsing FInstancedStruct Property: Json value should be of type Object, is of type: %ls", GetJsonTypeName(Value.Value->Type))
159           Объявляет — const TSharedPtr<FJsonObject>* StructObject;
160           Если (Value.Value->TryGetObject(StructObject))
162             Вызывает InstancedStruct.InitializeAs(Struct)
163             Объявляет — FText DeserializationError;
164             Если (DeserializeFromJson((*StructObject).ToSharedRef(), Struct, InstancedStruct.GetMutableMemory(), DeserializationError))
166               Объявляет — constexpr bool bHandledSuccess = true;
167               Возвращает bHandledSuccess
170             Вызывает UE_LOGF(LogAvaRundown, Error, "Rundown Json Parsing FInstancedStruct Property: Failed to deserialize: \"%ls\"", *DeserializationError.ToString())
173         Иначе
175           Вызывает UE_LOGF(LogAvaRundown, Error, "Rundown Json Parsing FInstancedStruct Property: Unknown Script Type: \"%ls\"", *Value.Key)
179       Возвращает bHandledButError
184 Возвращает false
```

<a id="sym-837278"></a>

## UE::AvaMedia::RundownSerializationUtils::Private::DeserializeFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 187 · function

```
bool UE::AvaMedia::RundownSerializationUtils::Private::DeserializeFromJson(const TSharedRef<FJsonObject> & InJsonObject,const UStruct * InStruct,void * InNativeObject,FText & OutErrorMessage)
```

AST · строки 187–196

```
189 Объявляет — FJsonObjectConverter::CustomImportCallback CustomCB;
190 Вызывает CustomCB.BindStatic(&ImportPropertyCallback)
192 Объявляет — constexpr int64 CheckFlags = 0;
193 Объявляет — constexpr int64 SkipFlags = 0;
194 Объявляет — constexpr bool bStrictMode = false;
195 Возвращает FJsonObjectConverter::JsonObjectToUStruct(InJsonObject, InStruct, InNativeObject, CheckFlags, SkipFlags, bStrictMode, &OutErrorMessage, &CustomCB)
```

<a id="sym-837279"></a>

## UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 203 · function

```
bool UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson(const UAvaRundown * InRundown,FArchive & InArchive,FText & OutErrorMessage)
```

AST · строки 203–233

```
205 Если (!IsValid(InRundown))
207   Записывает в OutErrorMessage значение LOCTEXT("SaveRundownJson_InvalidRundown", "Invalid rundown.")
208   Возвращает false
211 Если (CVarRundownNewJsonSerializer.GetValueOnGameThread())
213   Объявляет — const TSharedPtr<FJsonObject> JsonRundown = Private::SerializeToJson(InRundown);
215   Объявляет — const TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
216   Вызывает JsonRoot->SetStringField(TEXT("RundownFileVersion"), TEXT("1.0"))
217   Вызывает JsonRoot->SetObjectField(TEXT("Rundown"), JsonRundown)
219   Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&InArchive);
220   Если (!FJsonSerializer::Serialize(JsonRoot.ToSharedRef(), Writer))
222     Возвращает false
225 Иначе
229   Объявляет — FJsonStructSerializerBackend Backend(InArchive, EStructSerializerBackendFlags::Default);
230   Вызывает FStructSerializer::Serialize(InRundown, *InRundown->GetClass(), Backend, Private::FRundownSerializerPolicies())
232 Возвращает true
```

<a id="sym-837280"></a>

## UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 235 · function

```
bool UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson(const UAvaRundown * InRundown,const TCHAR * InFilepath,FText & OutErrorMessage)
```

AST · строки 235–247

```
237 Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(InFilepath));
238 Если (FileWriter)
240   Объявляет — const bool bSerialized = SaveRundownToJson(InRundown, *FileWriter, OutErrorMessage);
241   Вызывает FileWriter->Close()
242   Возвращает bSerialized
245 Записывает в OutErrorMessage значение LOCTEXT("SaveRundownJson_FailedFileWriting", "Failed to open file for writing.")
246 Возвращает false
```

<a id="sym-837281"></a>

## UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 249 · function

```
bool UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson(UAvaRundown * InRundown,FArchive & InArchive,FText & OutErrorMessage)
```

AST · строки 249–316

```
251 Если (!IsValid(InRundown))
253   Записывает в OutErrorMessage значение LOCTEXT("LoadRundownJson_InvalidRundown", "Invalid rundown.")
254   Возвращает false
259 Если (!InRundown->Empty())
262   Если (InRundown->IsPlaying())
264     Записывает в OutErrorMessage значение LOCTEXT("LoadRundownJson_RundownIsPlaying", "Cannot import on a playing rundown. Stop rundown playback first.")
266   Иначе
268     Записывает в OutErrorMessage значение LOCTEXT("LoadRundownJson_FailedClearRundown", "Failed to clear rundown content.")
270   Возвращает false
273 Объявляет — const int64 ArchivePosition = InArchive.Tell();
275 Объявляет — TSharedPtr<FJsonObject> JsonRoot = MakeShared<FJsonObject>();
276 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(&InArchive);
277 Если (!FJsonSerializer::Deserialize(JsonReader, JsonRoot))
279   Записывает в OutErrorMessage значение LOCTEXT("LoadRundownJson_FailedParseJson", "Couldn't parse json data.")
280   Возвращает false
283 Объявляет — bool bTryLoadLegacy = true;
284 Объявляет — bool bLoaded = false;
285 Объявляет — FText DeserializationError;
288 Если (const TSharedPtr<FJsonObject> RundownJson = JsonRoot->GetObjectField(TEXT("Rundown")))
290   Записывает в bTryLoadLegacy значение false
291   Записывает в bLoaded значение Private::DeserializeFromJson(RundownJson.ToSharedRef(), InRundown->GetClass(), InRundown, DeserializationError)
294 Если (bTryLoadLegacy)
296   Вызывает InArchive.Seek(ArchivePosition)
297   Объявляет — FJsonStructDeserializerBackend Backend(InArchive);
298   Записывает в bLoaded значение FStructDeserializer::Deserialize(InRundown, *InRundown->GetClass(), Backend, Private::FRundownDeserializerPolicies())
299   Если (!bLoaded)
301     Записывает в DeserializationError значение FText::FromString(Backend.GetLastErrorMessage())
305 Если (bLoaded)
307   Вызывает InRundown->PostLoad()
308   Вызывает InRundown->MarkPackageDirty()
310 Иначе
312   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("LoadRundownJson_DeserializerError", "Json Deserializer error: {0}"), DeserializationError)
315 Возвращает bLoaded
```

<a id="sym-837282"></a>

## UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 318 · function

```
bool UE::AvaMedia::RundownSerializationUtils::LoadRundownFromJson(UAvaRundown * InRundown,const TCHAR * InFilepath,FText & OutErrorMessage)
```

AST · строки 318–330

```
320 Объявляет — const TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(InFilepath));
321 Если (FileReader)
323   Объявляет — const bool bLoaded = LoadRundownFromJson(InRundown, *FileReader, OutErrorMessage);
324   Вызывает FileReader->Close()
325   Возвращает bLoaded
328 Записывает в OutErrorMessage значение LOCTEXT("FileNotFound", "File not found")
329 Возвращает false
```

<a id="sym-837283"></a>

## UE::AvaMedia::RundownSerializationUtils::SerializeRundownPageCommandToJsonString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 332 · function

```
bool UE::AvaMedia::RundownSerializationUtils::SerializeRundownPageCommandToJsonString(const FAvaRundownPageCommand * InRundownPageCommand,UStruct & InStruct,FString & OutString)
```

AST · строки 332–341

```
334 Объявляет — TArray<uint8> ValueAsBytes;
335 Объявляет — FMemoryWriter Writer = FMemoryWriter(ValueAsBytes);
336 Объявляет — FJsonStructSerializerBackend Backend(Writer, EStructSerializerBackendFlags::Default);
337 Вызывает FStructSerializer::Serialize(InRundownPageCommand, InStruct, Backend, Private::FRundownSerializerPolicies())
338 Вызывает Writer.Close()
339 Вызывает AvaMediaSerializationUtils::JsonValueConversion::BytesToString(ValueAsBytes, OutString)
340 Возвращает true
```

<a id="sym-837284"></a>

## UE::AvaMedia::RundownSerializationUtils::DeserializeRundownPageCommandFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownSerializationUtils.cpp, строка 343 · function

```
bool UE::AvaMedia::RundownSerializationUtils::DeserializeRundownPageCommandFromJson(FAvaRundownPageCommand * InRundownPageCommand,UStruct & InStruct,const FString & InString)
```

AST · строки 343–348

```
345 Объявляет — FMemoryReaderView Reader(AvaMediaSerializationUtils::JsonValueConversion::ValueToConstBytesView(InString));
346 Объявляет — FJsonStructDeserializerBackend Backend(Reader);
347 Возвращает FStructDeserializer::Deserialize(InRundownPageCommand, InStruct, Backend, Private::FRundownDeserializerPolicies())
```

<a id="sym-837285"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaRundownServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-837286"></a>

## UE::AvaRundownServer::Private::GetRundownEngineBuild

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 58 · function

```
EAvaRundownServerBuildTargetType UE::AvaRundownServer::Private::GetRundownEngineBuild()
```

AST · строки 58–77

```
60 Выбор ветви — switch (FApp::GetBuildTargetType())
62   Ветка EBuildTargetType::Unknown
63     Возвращает EAvaRundownServerBuildTargetType::Unknown
64   Ветка EBuildTargetType::Game
65     Возвращает EAvaRundownServerBuildTargetType::Game
66   Ветка EBuildTargetType::Server
67     Возвращает EAvaRundownServerBuildTargetType::Server
68   Ветка EBuildTargetType::Client
69     Возвращает EAvaRundownServerBuildTargetType::Client
70   Ветка EBuildTargetType::Editor
71     Возвращает EAvaRundownServerBuildTargetType::Editor
72   Ветка EBuildTargetType::Program
73     Возвращает EAvaRundownServerBuildTargetType::Program
74   Ветка default
75     Возвращает EAvaRundownServerBuildTargetType::Unknown
```

<a id="sym-837287"></a>

## UE::AvaRundownServer::Private::GetRundownEngineMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 79 · function

```
EAvaRundownServerEngineMode UE::AvaRundownServer::Private::GetRundownEngineMode()
```

AST · строки 79–108

```
81 Если (!GEngine)
83   Возвращает EAvaRundownServerEngineMode::Unknown
86 Если (IsRunningDedicatedServer())
88   Возвращает EAvaRundownServerEngineMode::Server
91 Если (IsRunningCommandlet())
93   Возвращает EAvaRundownServerEngineMode::Commandlet
97 Если (GEngine->IsEditor())
99   Возвращает EAvaRundownServerEngineMode::Editor
102 Если (IsRunningGame())
104   Возвращает EAvaRundownServerEngineMode::Game
107 Возвращает EAvaRundownServerEngineMode::Other
```

<a id="sym-837288"></a>

## UE::AvaRundownServer::Private::SanitizeInvalidCharsInline

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 110 · function

```
void UE::AvaRundownServer::Private::SanitizeInvalidCharsInline(FString & InOutText,const TCHAR * InvalidChars)
```

AST · строки 110–118

```
112 Объявляет — const TCHAR* InvalidChar = InvalidChars ? InvalidChars : TEXT("");
113 Цикл с условием — while (*InvalidChar)
115   Вызывает InOutText.ReplaceCharInline(*InvalidChar, TCHAR('_'), ESearchCase::CaseSensitive)
116   Операция — ++InvalidChar
```

<a id="sym-837289"></a>

## UE::AvaRundownServer::Private::SanitizePackageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 120 · function

```
FString UE::AvaRundownServer::Private::SanitizePackageName(const FString & InPackageName)
```

AST · строки 120–157

```
123 Объявляет — FString SanitizedName = InPackageName.Replace(TEXT("\\"), TEXT("/"));
126 Вызывает SanitizeInvalidCharsInline(SanitizedName, INVALID_LONGPACKAGE_CHARACTERS)
129 Объявляет — int32 CharIndex = 0;
130 Цикл с условием — while (CharIndex < SanitizedName.Len())
132   Если (SanitizedName[CharIndex] == TEXT('/'))
134     Объявляет — int32 SlashCount = 1;
135     Цикл с условием — while (CharIndex + SlashCount < SanitizedName.Len() && SanitizedName[CharIndex + SlashCount] == TEXT('/'))
138       Операция — SlashCount++
141     Если (SlashCount > 1)
143       Вызывает SanitizedName.RemoveAt(CharIndex + 1, SlashCount - 1, EAllowShrinking::No)
147   Операция — CharIndex++
151 Если (!SanitizedName.StartsWith(TEXT("/")))
153   Записывает в SanitizedName значение FString(TEXT("/")) + SanitizedName
156 Возвращает SanitizedName
```

<a id="sym-837290"></a>

## UE::AvaRundownServer::Private::GetPageInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 159 · function

```
FAvaRundownPageInfo UE::AvaRundownServer::Private::GetPageInfo(const UAvaRundown * InRundown,const FAvaRundownPage & InPage)
```

AST · строки 159–178

```
161 Объявляет — FAvaRundownPageInfo PageInfo;
162 Записывает в PageInfo.PageId значение InPage.GetPageId()
163 Записывает в PageInfo.PageName значение InPage.GetPageName()
164 Записывает в PageInfo.PageSummary значение InPage.GetPageSummary().ToString()
165 Записывает в PageInfo.FriendlyName значение InPage.GetPageFriendlyName().ToString()
166 Записывает в PageInfo.IsTemplate значение InPage.IsTemplate()
167 Записывает в PageInfo.TemplateId значение InPage.GetTemplateId()
168 Записывает в PageInfo.CombinedTemplateIds значение InPage.GetCombinedTemplateIds()
169 Записывает в PageInfo.AssetPath значение InPage.GetAssetPath(InRundown)
170 Записывает в PageInfo.Statuses значение InPage.GetPageStatuses(InRundown)
171 Записывает в PageInfo.TransitionLayerName значение InPage.GetTransitionLayer(InRundown).ToString()
172 Записывает в PageInfo.bTransitionLogicEnabled значение InPage.HasTransitionLogic(InRundown)
173 Записывает в PageInfo.Commands значение InPage.SaveInstancedCommands()
174 Записывает в PageInfo.OutputChannel значение InPage.GetChannelName().ToString()
175 Записывает в PageInfo.bIsEnabled значение InPage.IsEnabled()
176 Записывает в PageInfo.bIsPlaying значение InRundown->IsPagePlaying(InPage)
177 Возвращает PageInfo
```

<a id="sym-837291"></a>

## UE::AvaRundownServer::Private::LoadRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 183 · function

```
TStrongObjectPtr<UAvaRundown> UE::AvaRundownServer::Private::LoadRundown(const FSoftObjectPath & InRundownPath)
```

AST · строки 183–191

```
185 Объявляет — UObject* Object = InRundownPath.ResolveObject();
186 Если (!Object)
188   Записывает в Object значение InRundownPath.TryLoad()
190 Возвращает TStrongObjectPtr<UAvaRundown>(Cast<UAvaRundown>(Object))
```

<a id="sym-837292"></a>

## UE::AvaRundownServer::Private::SerializeChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 193 · function

```
FAvaRundownChannel UE::AvaRundownServer::Private::SerializeChannel(const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 193–214

```
195 Объявляет — FAvaRundownChannel Channel;
196 Записывает в Channel.Name значение InChannel.GetChannelName().ToString()
197 Записывает в Channel.State значение InChannel.GetState()
198 Записывает в Channel.Type значение InChannel.GetChannelType()
199 Записывает в Channel.IssueSeverity значение InChannel.GetIssueSeverity()
200 Объявляет — const TArray<UMediaOutput*>& MediaOutputs = InChannel.GetMediaOutputs();
201 Перебор — for (const UMediaOutput* MediaOutput : MediaOutputs)
203   Объявляет — FAvaRundownOutputDeviceItem DeviceItem;
204   Записывает в DeviceItem.Name значение MediaOutput->GetFName().ToString()
205   Записывает в DeviceItem.OutputInfo значение InChannel.GetMediaOutputInfo(MediaOutput)
206   Записывает в DeviceItem.OutputState значение InChannel.GetMediaOutputState(MediaOutput)
207   Записывает в DeviceItem.IssueSeverity значение InChannel.GetMediaOutputIssueSeverity(DeviceItem.OutputState, MediaOutput)
208   Записывает в DeviceItem.IssueMessages значение InChannel.GetMediaOutputIssueMessages(MediaOutput)
209   Записывает в DeviceItem.Data значение FAvaRundownServerMediaOutputUtils::SerializeMediaOutput(MediaOutput)
210   Вызывает Channel.Devices.Push(MoveTemp(DeviceItem))
213 Возвращает Channel
```

<a id="sym-837293"></a>

## UE::AvaRundownServer::Private::RecursiveFindOutputTreeItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 217 · function

```
FAvaOutputTreeItemPtr UE::AvaRundownServer::Private::RecursiveFindOutputTreeItem(const FAvaOutputTreeItemPtr & InOutputTreeItem,const FString & InDeviceName)
```

AST · строки 217–233

```
219 Если (!InOutputTreeItem->IsA<FAvaBroadcastOutputRootItem>() && InDeviceName == InOutputTreeItem->GetDisplayName().ToString())
221   Возвращает InOutputTreeItem
224 Перебор — for (const TSharedPtr<IAvaBroadcastOutputTreeItem>& Child : InOutputTreeItem->GetChildren())
226   Если (FAvaOutputTreeItemPtr TreeItem = RecursiveFindOutputTreeItem(Child, InDeviceName))
228     Возвращает TreeItem
232 Возвращает nullptr
```

<a id="sym-837294"></a>

## UE::AvaRundownServer::Private::FindChannelMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 235 · function

```
UMediaOutput * UE::AvaRundownServer::Private::FindChannelMediaOutput(const FAvaBroadcastOutputChannel & InOutputChannel,const FString & InOutputMediaName)
```

AST · строки 235–247

```
237 Объявляет — const TArray<UMediaOutput*>& MediaOutputs = InOutputChannel.GetMediaOutputs();
238 Перебор — for (UMediaOutput* MediaOutput : MediaOutputs)
240   Если (MediaOutput->GetName() == InOutputMediaName)
242     Возвращает MediaOutput
246 Возвращает nullptr
```

<a id="sym-837295"></a>

## UE::AvaRundownServer::Private::GetPlayingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 249 · function

```
TArray<int32> UE::AvaRundownServer::Private::GetPlayingPages(const UAvaRundown * InRundown,bool bInIsPreview,FName InChannelName)
```

AST · строки 249–252

```
251 Возвращает bInIsPreview ? InRundown->GetPreviewingPageIds(InChannelName) : InRundown->GetPlayingPageIds(InChannelName)
```

<a id="sym-837296"></a>

## UE::AvaRundownServer::Private::ContinuePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 254 · function

```
bool UE::AvaRundownServer::Private::ContinuePages(UAvaRundown * InRundown,const TArray<int32> & InPageIds,bool bInIsPreview,FName InPreviewChannelName,FString & OutFailureReason)
```

AST · строки 254–273

```
256 Объявляет — bool bSuccess = false;
257 Перебор — for (const int32 PageId : InPageIds)
259   Если (InRundown->CanContinuePage(PageId, bInIsPreview, InPreviewChannelName))
261     Обновляет bSuccess операцией |= с InRundown->ContinuePage(PageId, bInIsPreview, InPreviewChannelName)
263   Иначе
263     Если (bInIsPreview)
265       Вызывает OutFailureReason.Appendf(TEXT("PageId %d was not previewing on channel \"%s\". "), PageId, *InPreviewChannelName.ToString())
267     Иначе
269       Вызывает OutFailureReason.Appendf(TEXT("PageId %d was not playing. "), PageId)
272 Возвращает bSuccess
```

<a id="sym-837297"></a>

## UE::AvaRundownServer::Private::UpdatePagesValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 275 · function

```
bool UE::AvaRundownServer::Private::UpdatePagesValues(const UAvaRundown * InRundown,const TArray<int32> & InPageIds,bool bInIsPreview,FName InPreviewChannelName)
```

AST · строки 275–283

```
277 Объявляет — bool bSuccess = false;
278 Перебор — for (const int32 PageId : InPageIds)
280   Обновляет bSuccess операцией |= с InRundown->PushRuntimeRemoteControlValues(PageId, bInIsPreview, InPreviewChannelName)
282 Возвращает bSuccess
```

<a id="sym-837298"></a>

## UE::AvaRundownServer::Private::GetPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 285 · function

```
TArray<int32> UE::AvaRundownServer::Private::GetPageIds(TConstArrayView<TWeakObjectPtr<UAvaRundownPagePlayer>> InPagePlayers)
```

AST · строки 285–297

```
287 Объявляет — TArray<int32> PageIds;
288 Вызывает PageIds.Reserve(InPagePlayers.Num())
289 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PagePlayerWeak : InPagePlayers)
291   Если (const UAvaRundownPagePlayer* PagePlayer = PagePlayerWeak.Get())
293     Вызывает PageIds.Add(PagePlayer->PageId)
296 Возвращает PageIds
```

<a id="sym-837299"></a>

## UE::AvaRundownServer::Private::FillPageTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 299 · function

```
void UE::AvaRundownServer::Private::FillPageTransitionInfo(const UAvaRundownPageTransition & InPageTransition,FAvaRundownPageTransitionEvent & OutMessage)
```

AST · строки 299–306

```
301 Записывает в OutMessage.Channel значение InPageTransition.GetChannelName().ToString()
302 Записывает в OutMessage.TransitionId значение InPageTransition.GetTransitionId()
303 Записывает в OutMessage.EnteringPageIds значение GetPageIds(InPageTransition.GetEnterPlayers())
304 Записывает в OutMessage.PlayingPageIds значение GetPageIds(InPageTransition.GetPlayingPlayers())
305 Записывает в OutMessage.ExitingPageIds значение GetPageIds(InPageTransition.GetExitPlayers())
```

<a id="sym-837300"></a>

## FAvaRundownServer::FChannelImage::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 323 · function

```
void FAvaRundownServer::FChannelImage::UpdateRenderTarget(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat,const FLinearColor & InClearColor)
```

AST · строки 323–332

```
325 Если (!RenderTarget.IsValid())
327   Объявляет — static const FName ChannelImageRenderTargetBaseName = TEXT("AvaRundownServer_ChannelImageRenderTarget");
328   Вызывает RenderTarget.Reset(UE::AvaMediaRenderTargetUtils::CreateDefaultRenderTarget(ChannelImageRenderTargetBaseName))
331 Вызывает UE::AvaMediaRenderTargetUtils::UpdateRenderTarget(RenderTarget.Get(), FIntPoint(InSizeX, InSizeY), InFormat, InClearColor)
```

<a id="sym-837301"></a>

## FAvaRundownServer::FChannelImage::UpdateRawPixels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 334 · function

```
void FAvaRundownServer::FChannelImage::UpdateRawPixels(int32 InSizeX,int32 InSizeY)
```

AST · строки 334–339

```
336 Записывает в SizeX значение InSizeX
337 Записывает в SizeY значение InSizeY
338 Вызывает RawPixels.SetNum(InSizeX * InSizeY)
```

<a id="sym-837302"></a>

## FAvaRundownServer::FAvaRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 342 · function

```
FAvaRundownServer::FAvaRundownServer()
```

AST · строки 342–345

```
343 Пустое тело функции.
```

<a id="sym-837303"></a>

## FAvaRundownServer::~FAvaRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 347 · function

```
FAvaRundownServer::~FAvaRundownServer()
```

AST · строки 347–360

```
349 Вызывает RemovePlaybackDelegates()
350 Вызывает RemoveBroadcastDelegates(&UAvaBroadcast::Get())
351 Вызывает RemoveEditorDelegates()
353 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
355 Перебор — for (IConsoleObject* ConsoleCommand : ConsoleCommands)
357   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCommand)
359 Вызывает ConsoleCommands.Empty()
```

<a id="sym-837304"></a>

## FAvaRundownServer::GetMessageAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 362 · function

```
const FMessageAddress & FAvaRundownServer::GetMessageAddress() const
```

Границы Ctags · строки 362–370

```
364 Если (MessageEndpoint.IsValid())
366   Возвращает MessageEndpoint->GetAddress()
368 Объявляет — static FMessageAddress InvalidMessageAddress;
369 Возвращает InvalidMessageAddress
```

<a id="sym-837305"></a>

## FAvaRundownServer::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 372 · function

```
void FAvaRundownServer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 372–389

```
374 Перебор — for (const TPair<FSoftObjectPath, TWeakPtr<FRundownEntry>>& RundownEntryWeak : LoadedRundownCache)
376   Если (const TSharedPtr<FRundownEntry> RundownEntry = RundownEntryWeak.Value.Pin())
378     Вызывает RundownEntry->AddReferencedObjects(InCollector)
382 Перебор — for (TPair<FSoftObjectPath, TObjectPtr<UAvaRundown>>& ManagedRundown : ManagedRundowns)
384   Если (IsValid(ManagedRundown.Value.Get()))
386     Вызывает InCollector.AddReferencedObject(ManagedRundown.Value)
```

<a id="sym-837306"></a>

## FAvaRundownServer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 391 · function

```
FString FAvaRundownServer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAvaRundownServer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает TEXT("FAvaRundownServer")
```

<a id="sym-837307"></a>

## FAvaRundownServer::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 396 · function

```
void FAvaRundownServer::Init(const FString & InAssignedHostName)
```

AST · строки 396–461

```
398 Записывает в HostName значение InAssignedHostName.IsEmpty() ? FPlatformProcess::ComputerName() : InAssignedHostName
400 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("MotionDesignRundownServer") .Handling<FAvaRundownPing>(this, &FAvaRundownServer::HandleRundownPing) .Handling<FAvaRundownGetServerInfo>(this, &FAvaRundownServer::HandleGetRundownServerInfo) .Handling<FAvaRundownGetPlayableAssets>(this, &FAvaRundownServer::HandleGetPlayableAssets) .Handling<FAvaRundownGetRundowns>(this, &FAvaRundownServer::HandleGetRundowns) .Handling<FAvaRundownLoadRundown>(this, &FAvaRundownServer::HandleLoadRundown) .Handling<FAvaRundownCreateRundown>(this, &FAvaRundownServer::HandleCreateRundown) .Handling<FAvaRundownDeleteRundown>(this, &FAvaRundownServer::HandleDeleteRundown) .Handling<FAvaRundownImportRundown>(this, &FAvaRundownServer::HandleImportRundown) .Handling<FAvaRundownExportRundown>(this, &FAvaRundownServer::HandleExportRundown) .Handling<FAvaRundownSaveRundown>(this, &FAvaRundownServer::HandleSaveRundown) .Handling<FAvaRundownCreatePage>(this, &FAvaRundownServer::HandleCreatePage) .Handling<FAvaRundownDeletePage>(this, &FAvaRundownServer::HandleDeletePage) .Handling<FAvaRundownCreateTemplate>(this, &FAvaRundownServer::HandleCreateTemplate) .Handling<FAvaRundownCreateComboTemplate>(this, &FAvaRundownServer::HandleCreateComboTemplate) .Handling<FAvaRundownDeleteTemplate>(this, &FAvaRundownServer::HandleDeleteTemplate) .Handling<FAvaRundownChangeTemplateBP>(this, &FAvaRundownServer::HandleChangeTemplateBP) .Handling<FAvaRundownGetPages>(this, &FAvaRundownServer::HandleGetPages) .Handling<FAvaRundownGetPageDetails>(this, &FAvaRundownServer::HandleGetPageDetails) .Handling<FAvaRundownPageChangeChannel>(this, &FAvaRundownServer::HandleChangePageChannel) .Handling<FAvaRundownChangePageName>(this, &FAvaRundownServer::HandleChangePageName) .Handling<FAvaRundownUpdatePageFromRCP>(this, &FAvaRundownServer::HandleUpdatePageFromRCP) .Handling<FAvaRundownPageAction>(this, &FAvaRundownServer::HandlePageAction) .Handling<FAvaRundownPagePreviewAction>(this, &FAvaRundownServer::HandlePagePreviewAction) .Handling<FAvaRundownPageActions>(this, &FAvaRundownServer::HandlePageActions) .Handling<FAvaRundownPagePreviewActions>(this, &FAvaRundownServer::HandlePagePreviewActions) .Handling<FAvaRundownTransitionAction>(this, &FAvaRundownServer::HandleTransitionAction) .Handling<FAvaRundownTransitionLayerAction>(this, &FAvaRundownServer::HandleTransitionLayerAction) .Handling<FAvaRundownGetProfiles>(this, &FAvaRundownServer::HandleGetProfiles) .Handling<FAvaRundownDuplicateProfile>(this, &FAvaRundownServer::HandleDuplicateProfile) .Handling<FAvaRundownCreateProfile>(this, &FAvaRundownServer::HandleCreateProfile) .Handling<FAvaRundownRenameProfile>(this, &FAvaRundownServer::HandleRenameProfile) .Handling<FAvaRundownDeleteProfile>(this, &FAvaRundownServer::HandleDeleteProfile) .Handling<FAvaRundownSetCurrentProfile>(this, &FAvaRundownServer::HandleSetCurrentProfile) .Handling<FAvaRundownGetChannel>(this, &FAvaRundownServer::HandleGetChannel) .Handling<FAvaRundownGetChannels>(this, &FAvaRundownServer::HandleGetChannels) .Handling<FAvaRundownChannelAction>(this, &FAvaRundownServer::HandleChannelAction) .Handling<FAvaRundownChannelEditAction>(this, &FAvaRundownServer::HandleChannelEditAction) .Handling<FAvaRundownRenameChannel>(this, &FAvaRundownServer::HandleRenameChannel) .Handling<FAvaRundownGetDevices>(this, &FAvaRundownServer::HandleGetDevices) .Handling<FAvaRundownAddChannelDevice>(this, &FAvaRundownServer::HandleAddChannelDevice) .Handling<FAvaRundownEditChannelDevice>(this, &FAvaRundownServer::HandleEditChannelDevice) .Handling<FAvaRundownRemoveChannelDevice>(this, &FAvaRundownServer::HandleRemoveChannelDevice) .Handling<FAvaRundownGetChannelImage>(this, &FAvaRundownServer::HandleGetChannelImage) .Handling<FAvaRundownGetChannelQualitySettings>(this, &FAvaRundownServer::HandleGetChannelQualitySettings) .Handling<FAvaRundownSetChannelQualitySettings>(this, &FAvaRundownServer::HandleSetChannelQualitySettings) .Handling<FAvaRundownSaveBroadcast>(this, &FAvaRundownServer::HandleSaveBroadcast) .NotificationHandling(FOnBusNotification::CreateSP(this, &FAvaRundownServer::OnMessageBusNotification)) .ReceivingOnThread(ENamedThreads::GameThread)
450 Если (MessageEndpoint.IsValid())
453   Вызывает MessageEndpoint->Subscribe<FAvaRundownPing>()
455   Вызывает SetupPlaybackDelegates()
456   Вызывает SetupBroadcastDelegates(&UAvaBroadcast::Get())
457   Вызывает SetupEditorDelegates()
459   Вызывает UE_LOGF(LogAvaRundownServer, Log, "Motion Design Rundown Server \"%ls\" Started.", *HostName)
```

<a id="sym-837308"></a>

## FAvaRundownServer::SetupPlaybackDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 463 · function

```
void FAvaRundownServer::SetupPlaybackDelegates()
```

AST · строки 463–470

```
465 Объявляет — FAvaPlaybackManager& Manager = IAvaMediaModule::Get().GetLocalPlaybackManager();
466 Вызывает Manager.OnPlaybackInstanceStatusChanged.AddSP(this, &FAvaRundownServer::OnPlaybackInstanceStatusChanged)
468 Вызывает UAvaPlayable::OnSequenceEvent().AddSP(this, &FAvaRundownServer::OnPlayableSequenceEvent)
469 Вызывает UAvaPlayable::OnTransitionEvent().AddSP(this, &FAvaRundownServer::OnPlayableTransitionEvent)
```

<a id="sym-837309"></a>

## FAvaRundownServer::SetupBroadcastDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 472 · function

```
void FAvaRundownServer::SetupBroadcastDelegates(UAvaBroadcast * InBroadcast)
```

AST · строки 472–477

```
474 Вызывает RemoveBroadcastDelegates(InBroadcast)
475 Вызывает InBroadcast->GetOnChannelsListChanged().AddSP(this, &FAvaRundownServer::OnBroadcastChannelListChanged)
476 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddSP(this, &FAvaRundownServer::OnBroadcastChannelChanged)
```

<a id="sym-837310"></a>

## FAvaRundownServer::SetupEditorDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 479 · function

```
void FAvaRundownServer::SetupEditorDelegates()
```

AST · строки 479–488

```
481 Вызывает RemoveEditorDelegates()
482 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
483 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &FAvaRundownServer::OnAssetAdded)
484 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &FAvaRundownServer::OnAssetRemoved)
485 Ветка препроцессора — #if WITH_EDITOR
486   Вызывает FEditorDelegates::OnAssetsPreDelete.AddSP(this, &FAvaRundownServer::OnAssetsPreDelete)
```

<a id="sym-837311"></a>

## FAvaRundownServer::RemovePlaybackDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 490 · function

```
void FAvaRundownServer::RemovePlaybackDelegates() const
```

AST · строки 490–501

```
492 Объявляет — const IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
493 Если (AvaMediaModule.IsLocalPlaybackManagerAvailable())
495   Объявляет — FAvaPlaybackManager& Manager = AvaMediaModule.GetLocalPlaybackManager();
496   Вызывает Manager.OnPlaybackInstanceStatusChanged.RemoveAll(this)
499 Вызывает UAvaPlayable::OnSequenceEvent().RemoveAll(this)
500 Вызывает UAvaPlayable::OnTransitionEvent().RemoveAll(this)
```

<a id="sym-837312"></a>

## FAvaRundownServer::RemoveBroadcastDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 503 · function

```
void FAvaRundownServer::RemoveBroadcastDelegates(UAvaBroadcast * InBroadcast) const
```

AST · строки 503–507

```
505 Вызывает InBroadcast->GetOnChannelsListChanged().RemoveAll(this)
506 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
```

<a id="sym-837313"></a>

## FAvaRundownServer::RemoveEditorDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 509 · function

```
void FAvaRundownServer::RemoveEditorDelegates() const
```

AST · строки 509–517

```
511 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
512 Вызывает AssetRegistryModule.Get().OnAssetAdded().RemoveAll(this)
513 Вызывает AssetRegistryModule.Get().OnAssetRemoved().RemoveAll(this)
514 Ветка препроцессора — #if WITH_EDITOR
515   Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
```

<a id="sym-837314"></a>

## FAvaRundownServer::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 519 · function

```
void FAvaRundownServer::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams) const
```

AST · строки 519–529

```
521 Объявляет — FAvaRundownPageListChanged* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPageListChanged>();
522 Записывает в ReplyMessage->Rundown значение FSoftObjectPath(InParams.Rundown).ToString()
523 Записывает в ReplyMessage->ListType значение InParams.PageListReference.Type
524 Записывает в ReplyMessage->SubListId значение InParams.PageListReference.SubListId
525 Записывает в ReplyMessage->ChangeType значение static_cast<uint8>(InParams.ChangeType)
526 Записывает в ReplyMessage->AffectedPages значение InParams.AffectedPages
528 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837315"></a>

## FAvaRundownServer::OnPagesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 531 · function

```
void FAvaRundownServer::OnPagesChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,EAvaRundownPageChanges InChange) const
```

AST · строки 531–560

```
533 Если (EnumHasAnyFlags(InChange, EAvaRundownPageChanges::AnimationSettings))
535   Вызывает PageAnimSettingsChanged(InRundown, InPage)
537 Если (EnumHasAnyFlags(InChange, EAvaRundownPageChanges::Blueprint))
539   Вызывает PageBlueprintChanged(InRundown, InPage, InPage.GetAssetPath(InRundown).ToString())
541 Если (EnumHasAnyFlags(InChange, EAvaRundownPageChanges::Status))
543   Вызывает PageStatusChanged(InRundown, InPage)
545 Если (EnumHasAnyFlags(InChange, EAvaRundownPageChanges::Channel))
547   Вызывает PageChannelChanged(InRundown, InPage, InPage.GetChannelName().ToString())
549 Если (EnumHasAnyFlags(InChange, EAvaRundownPageChanges::Name))
551   Вызывает PageNameChanged(InRundown, InPage, /*bInFriendlyName*/ false)
553 Если (EnumHasAnyFlags(InChange, EAvaRundownPageChanges::FriendlyName))
555   Вызывает PageNameChanged(InRundown, InPage, /*bInFriendlyName*/ true)
```

<a id="sym-837316"></a>

## FAvaRundownServer::PageStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 561 · function

```
void FAvaRundownServer::PageStatusChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage) const
```

AST · строки 561–567

```
563 Объявляет — FAvaRundownPagesStatuses* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPagesStatuses>();
564 Записывает в ReplyMessage->Rundown значение FSoftObjectPath(InRundown).ToString()
565 Записывает в ReplyMessage->PageInfo значение UE::AvaRundownServer::Private::GetPageInfo(InRundown, InPage)
566 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837317"></a>

## FAvaRundownServer::PageBlueprintChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 569 · function

```
void FAvaRundownServer::PageBlueprintChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const FString & InBlueprintPath) const
```

AST · строки 569–576

```
571 Объявляет — FAvaRundownPageBlueprintChanged* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPageBlueprintChanged>();
572 Записывает в ReplyMessage->Rundown значение FSoftObjectPath(InRundown).ToString()
573 Записывает в ReplyMessage->PageId значение InPage.GetPageId()
574 Записывает в ReplyMessage->BlueprintPath значение InBlueprintPath
575 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837318"></a>

## FAvaRundownServer::PageChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 578 · function

```
void FAvaRundownServer::PageChannelChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const FString & InChannelName) const
```

AST · строки 578–585

```
580 Объявляет — FAvaRundownPageChannelChanged* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPageChannelChanged>();
581 Записывает в ReplyMessage->Rundown значение FSoftObjectPath(InRundown).ToString()
582 Записывает в ReplyMessage->PageId значение InPage.GetPageId()
583 Записывает в ReplyMessage->ChannelName значение InChannelName
584 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837319"></a>

## FAvaRundownServer::PageNameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 587 · function

```
void FAvaRundownServer::PageNameChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,bool bInFriendlyName) const
```

AST · строки 587–595

```
589 Объявляет — FAvaRundownPageNameChanged* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPageNameChanged>();
590 Записывает в ReplyMessage->Rundown значение FSoftObjectPath(InRundown).ToString()
591 Записывает в ReplyMessage->PageId значение InPage.GetPageId()
592 Записывает в ReplyMessage->PageName значение bInFriendlyName ? InPage.GetPageFriendlyName().ToString() : InPage.GetPageName()
593 Записывает в ReplyMessage->bFriendlyName значение bInFriendlyName
594 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837320"></a>

## FAvaRundownServer::PageAnimSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 597 · function

```
void FAvaRundownServer::PageAnimSettingsChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage) const
```

AST · строки 597–603

```
599 Объявляет — FAvaRundownPageAnimSettingsChanged* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPageAnimSettingsChanged>();
600 Записывает в ReplyMessage->Rundown значение FSoftObjectPath(InRundown).ToString()
601 Записывает в ReplyMessage->PageId значение InPage.GetPageId()
602 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837321"></a>

## FAvaRundownServer::OnBroadcastChannelListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 605 · function

```
void FAvaRundownServer::OnBroadcastChannelListChanged(const FAvaBroadcastProfile & InProfile) const
```

AST · строки 605–624

```
607 Если (ClientAddresses.IsEmpty())
609   Завершает вызов без значения
612 Объявляет — FAvaRundownChannelListChanged* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownChannelListChanged>();
614 Объявляет — const TArray<FAvaBroadcastOutputChannel*>& OutputChannels = InProfile.GetChannels();
616 Вызывает ReplyMessage->Channels.Reserve(OutputChannels.Num())
618 Перебор — for (const FAvaBroadcastOutputChannel* OutputChannel : OutputChannels)
620   Объявляет — FAvaRundownChannel Channel = UE::AvaRundownServer::Private::SerializeChannel(*OutputChannel);
621   Вызывает ReplyMessage->Channels.Push(MoveTemp(Channel))
623 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837322"></a>

## FAvaRundownServer::OnBroadcastChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 626 · function

```
void FAvaRundownServer::OnBroadcastChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange) const
```

AST · строки 626–637

```
628 Если (ClientAddresses.IsEmpty())
630   Завершает вызов без значения
633 Объявляет — FAvaRundownChannelResponse* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownChannelResponse>();
635 Записывает в ReplyMessage->Channel значение UE::AvaRundownServer::Private::SerializeChannel(InChannel)
636 Вызывает SendResponse(ReplyMessage, ClientAddresses)
```

<a id="sym-837323"></a>

## FAvaRundownServer::OnAssetAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 639 · function

```
void FAvaRundownServer::OnAssetAdded(const FAssetData & InAssetData) const
```

Передаёт управление NotifyAssetEvent с аргументами InAssetData, EAvaRundownAssetEvent::Added. Сам вызов записан как отдельная инструкция.

AST · строки 639–642

```
641 Вызывает NotifyAssetEvent(InAssetData, EAvaRundownAssetEvent::Added)
```

<a id="sym-837324"></a>

## FAvaRundownServer::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 644 · function

```
void FAvaRundownServer::OnAssetRemoved(const FAssetData & InAssetData) const
```

Передаёт управление NotifyAssetEvent с аргументами InAssetData, EAvaRundownAssetEvent::Removed. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает NotifyAssetEvent(InAssetData, EAvaRundownAssetEvent::Removed)
```

<a id="sym-837325"></a>

## FAvaRundownServer::OnAssetsPreDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 649 · function

```
void FAvaRundownServer::OnAssetsPreDelete(const TArray<UObject * > & InObjects)
```

AST · строки 649–665

```
651 Перебор — for (UObject* Object : InObjects)
653   Если (const UAvaRundown* Rundown = Cast<UAvaRundown>(Object))
656     Вызывает EditCommandContext.ConditionalFlush(SharedThis(this), Rundown)
659     Если (!Rundown->IsPlaying())
661       Вызывает PlaybackCommandContext.ConditionalFlush(SharedThis(this), Rundown)
```

<a id="sym-837326"></a>

## FAvaRundownServer::HandleRundownPing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 667 · function

```
void FAvaRundownServer::HandleRundownPing(const FAvaRundownPing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 667–700

```
669 Если (!InMessage.bAuto)
671   Вызывает UE_LOGF(LogAvaRundownServer, Log, "Received Ping request from %ls", *InContext->GetSender().ToString())
674 Объявляет — FAvaRundownPong* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPong>();
675 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
676 Записывает в ReplyMessage->bAuto значение InMessage.bAuto
678 Объявляет — using namespace UE::AvaRundownServer::Private;
681 Объявляет — const int32 RequestedApiVersion = InMessage.RequestedApiVersion != -1 ? InMessage.RequestedApiVersion : EAvaRundownApiVersion::LatestVersion;
684 Объявляет — int32 HonoredApiVersion = EAvaRundownApiVersion::LatestVersion;
686 Если (RequestedApiVersion >= CurrentMinimumApiVersion && RequestedApiVersion <= EAvaRundownApiVersion::LatestVersion)
688   Записывает в HonoredApiVersion значение RequestedApiVersion
691 Записывает в ReplyMessage->ApiVersion значение HonoredApiVersion
692 Записывает в ReplyMessage->MinimumApiVersion значение CurrentMinimumApiVersion
693 Записывает в ReplyMessage->LatestApiVersion значение EAvaRundownApiVersion::LatestVersion
694 Записывает в ReplyMessage->HostName значение HostName
696 Объявляет — FClientInfo& ClientInfo = GetOrAddClientInfo(InContext->GetSender());
697 Записывает в ClientInfo.ApiVersion значение HonoredApiVersion
699 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837327"></a>

## FAvaRundownServer::HandleGetRundownServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 702 · function

```
void FAvaRundownServer::HandleGetRundownServerInfo(const FAvaRundownGetServerInfo & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 702–725

```
704 Объявляет — FAvaRundownServerInfo* ServerInfo = FMessageEndpoint::MakeMessage<FAvaRundownServerInfo>();
705 Записывает в ServerInfo->RequestId значение InMessage.RequestId
707 Объявляет — const FClientInfo* ClientInfo = GetClientInfo(InContext->GetSender());
708 Записывает в ServerInfo->ApiVersion значение ClientInfo ? ClientInfo->ApiVersion : EAvaRundownApiVersion::Unspecified
709 Записывает в ServerInfo->MinimumApiVersion значение UE::AvaRundownServer::Private::CurrentMinimumApiVersion
710 Записывает в ServerInfo->LatestApiVersion значение EAvaRundownApiVersion::LatestVersion
711 Записывает в ServerInfo->HostName значение HostName
712 Записывает в ServerInfo->EngineVersion значение FNetworkVersion::GetLocalNetworkVersion()
713 Записывает в ServerInfo->InstanceId значение FApp::GetInstanceId()
714 Записывает в ServerInfo->InstanceBuild значение UE::AvaRundownServer::Private::GetRundownEngineBuild()
715 Записывает в ServerInfo->InstanceMode значение UE::AvaRundownServer::Private::GetRundownEngineMode()
716 Записывает в ServerInfo->SessionId значение FApp::GetSessionId()
717 Записывает в ServerInfo->ProjectName значение FApp::GetProjectName()
718 Записывает в ServerInfo->ProjectDir значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
720 Объявляет — const URemoteControlSettings* RCSettings = GetDefault<URemoteControlSettings>();
721 Записывает в ServerInfo->RemoteControlHttpServerPort значение RCSettings->RemoteControlHttpServerPort
722 Записывает в ServerInfo->RemoteControlWebSocketServerPort значение RCSettings->RemoteControlWebSocketServerPort
724 Вызывает SendResponse(ServerInfo, InContext->GetSender())
```

<a id="sym-837328"></a>

## FAvaRundownServer::HandleGetPlayableAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 727 · function

```
void FAvaRundownServer::HandleGetPlayableAssets(const FAvaRundownGetPlayableAssets & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 727–767

```
729 Объявляет — FAvaRundownPlayableAssets* Response = FMessageEndpoint::MakeMessage<FAvaRundownPlayableAssets>();
730 Записывает в Response->RequestId значение InMessage.RequestId
732 Если (const IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
734   Объявляет — FARFilter Filter;
737   Вызывает Filter.ClassPaths.Add(UWorld::StaticClass()->GetClassPathName())
739   Объявляет — TArray<FAssetData> Assets;
740   Вызывает AssetRegistry->GetAssets(Filter, Assets)
742   Перебор — for (const FAssetData& AssetData : Assets)
744     Если (FAvaPlaybackUtils::IsPlayableAsset(AssetData))
746       Если (!InMessage.Query.IsEmpty())
748         Если (AssetData.AssetName.ToString().Contains(*InMessage.Query))
750           Вызывает Response->Assets.Add(AssetData.ToSoftObjectPath())
753       Иначе
755         Вызывает Response->Assets.Add(AssetData.ToSoftObjectPath())
758       Если (InMessage.Limit > 0 && Response->Assets.Num() >= InMessage.Limit)
760         Выходит из ближайшего цикла или switch — break;
766 Вызывает SendResponse(Response, InContext->GetSender())
```

<a id="sym-837329"></a>

## FAvaRundownServer::HandleGetRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 769 · function

```
void FAvaRundownServer::HandleGetRundowns(const FAvaRundownGetRundowns & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 769–799

```
771 Объявляет — FAvaRundownRundowns* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownRundowns>();
773 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
776 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
778   Объявляет — TArray<FAssetData> Assets;
779   Если (AssetRegistry->GetAssetsByClass(UAvaRundown::StaticClass()->GetClassPathName(), Assets))
781     Вызывает ReplyMessage->Rundowns.Reserve(Assets.Num())
782     Перебор — for (const FAssetData& Data : Assets)
784       Вызывает ReplyMessage->Rundowns.Add(Data.ToSoftObjectPath().ToString())
790 Перебор — for (const TPair<FSoftObjectPath, TObjectPtr<UAvaRundown>>& ManagedRundown : ManagedRundowns)
792   Если (IsValid(ManagedRundown.Value))
794     Вызывает ReplyMessage->Rundowns.AddUnique(ManagedRundown.Key.ToString())
798 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837330"></a>

## FAvaRundownServer::HandleLoadRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 801 · function

```
void FAvaRundownServer::HandleLoadRundown(const FAvaRundownLoadRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 801–819

```
804 Если (!InMessage.Rundown.IsEmpty())
806   Объявляет — const FSoftObjectPath NewRundownPath(InMessage.Rundown);
807   Объявляет — const UAvaRundown* Rundown = GetOrLoadRundownForContext(NewRundownPath, PlaybackCommandContext);
809   Если (!Rundown)
811     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Rundown \"%s\" not loaded."), *InMessage.Rundown)
813     Завершает вызов без значения
817 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Rundown \"%s\" loaded."), *PlaybackCommandContext.GetCurrentRundownPath().ToString())
```

<a id="sym-837331"></a>

## FAvaRundownServer::HandleCreateRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 821 · function

```
void FAvaRundownServer::HandleCreateRundown(const FAvaRundownCreateRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 821–898

```
823 Если (InMessage.PackagePath.IsEmpty() || InMessage.AssetName.IsEmpty())
825   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"CreateRundown\" Failed: No rundown path/name specified."))
827   Завершает вызов без значения
830 Объявляет — using namespace UE::AvaRundownServer;
832 Объявляет — FString PackageName = Private::SanitizePackageName(InMessage.PackagePath + TEXT("/") + InMessage.AssetName);
834 Ветка препроцессора — #if WITH_EDITOR
835   Объявляет — const bool bTransient = InMessage.bTransient;
836   Ветка препроцессора — #else
837     Объявляет — const bool bTransient = true;
840 Если (bTransient)
842   Объявляет — static const FString GamePath(TEXT("/Game"));
843   Если (PackageName.StartsWith(GamePath))
845     Записывает в PackageName значение PackageName.Mid(GamePath.Len())
848   Объявляет — static const FString TempPath(TEXT("/Temp"));
851   Если (!PackageName.StartsWith(TempPath))
853     Записывает в PackageName значение Private::SanitizePackageName(TempPath + TEXT("/") + PackageName)
857 Если (FindPackage(nullptr, *PackageName))
859   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"CreateRundown\" Failed: Requested package \"%s\" already exists."), *PackageName)
861   Завершает вызов без значения
864 Объявляет — UPackage* const RundownPackage = CreatePackage(*PackageName);
866 Если (!RundownPackage)
868   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"CreateRundown\" Failed: Requested package \"%s\" could not be created."), *PackageName)
870   Завершает вызов без значения
873 Если (bTransient)
875   Вызывает RundownPackage->SetFlags(RF_Transient)
878 Объявляет — constexpr EObjectFlags AssetFlags = RF_Public|RF_Standalone|RF_Transactional;
879 Объявляет — constexpr EObjectFlags TransientFlags = RF_Public|RF_Transactional;
880 Объявляет — UAvaRundown* Rundown = NewObject<UAvaRundown>(RundownPackage, FName(*InMessage.AssetName), bTransient ? TransientFlags : AssetFlags);
882 Если (!bTransient)
884   Вызывает FAssetRegistryModule::AssetCreated(Rundown)
885   Вызывает RundownPackage->MarkPackageDirty()
889 Объявляет — const FSoftObjectPath RundownPath(Rundown);
891 Если (bTransient)
893   Вызывает ManagedRundowns.Add(RundownPath, Rundown)
896 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Rundown \"%s\" Created."), *RundownPath.ToString())
```

<a id="sym-837332"></a>

## FAvaRundownServer::HandleDeleteRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 900 · function

```
void FAvaRundownServer::HandleDeleteRundown(const FAvaRundownDeleteRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 900–958

```
903 Если (InMessage.Rundown.IsEmpty())
905   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteRundown\": Rundown asset not specified."))
907   Завершает вызов без значения
910 Объявляет — FSoftObjectPath RundownPath(InMessage.Rundown);
914 Объявляет — UAvaRundown* Rundown = Cast<UAvaRundown>(RundownPath.ResolveObject());
915 Если (Rundown && Rundown->IsPlaying())
917   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteRundown\": Rundown is currently playing. It must be stopped first."))
919   Завершает вызов без значения
922 Если (ManagedRundowns.Remove(RundownPath) > 0)
925   Вызывает EditCommandContext.ConditionalFlush(SharedThis(this), RundownPath)
926   Вызывает PlaybackCommandContext.ConditionalFlush(SharedThis(this), RundownPath)
927   Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
929   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"DeleteRundown\": Rundown \"%s\" removed."), *InMessage.Rundown)
931   Завершает вызов без значения
934 Ветка препроцессора — #if WITH_EDITOR
935   Объявляет — FAssetData RundownAsset;
936   Если (FAssetRegistryModule::GetRegistry().TryGetAssetByObjectPath(RundownPath, RundownAsset) == UE::AssetRegistry::EExists::Exists)
938     Объявляет — TArray<FAssetData> AssetData;
939     Вызывает AssetData.Add(RundownAsset)
940     Объявляет — int32 NumDeleted = ObjectTools::DeleteAssets(AssetData, /*bShowConfirmation*/ false);
942     Если (NumDeleted == AssetData.Num())
944       Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"DeleteRundown\": Rundown \"%s\" deleted."), *InMessage.Rundown)
947     Иначе
949       Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteRundown\": Rundown \"%s\" could not be deleted."), *InMessage.Rundown)
952     Завершает вызов без значения
956 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteRundown\": Rundown \"%s\" not found."), *InMessage.Rundown)
```

<a id="sym-837333"></a>

## FAvaRundownServer::HandleImportRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 960 · function

```
void FAvaRundownServer::HandleImportRundown(const FAvaRundownImportRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 960–1007

```
962 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
963 Если (!Rundown)
965   Завершает вызов без значения
968 Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
971 Если (!InMessage.RundownFile.IsEmpty())
973   Объявляет — FText ErrorMessage;
974   Если (LoadRundownFromJson(Rundown, *InMessage.RundownFile, ErrorMessage))
976     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ImportRundown\": Loaded from file \"%s\"."), *InMessage.RundownFile)
979   Иначе
981     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ImportRundown\": Failed to load from file \"%s\". Reason: %s"), *InMessage.RundownFile, *ErrorMessage.ToString())
984   Завершает вызов без значения
988 Если (!InMessage.RundownData.IsEmpty())
990   Объявляет — FText ErrorMessage;
991   Объявляет — FMemoryReaderView Reader(UE::AvaMediaSerializationUtils::JsonValueConversion::ValueToConstBytesView(InMessage.RundownData));
992   Если (LoadRundownFromJson(Rundown, Reader, ErrorMessage))
994     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ImportRundown\": Loaded from data."))
997   Иначе
999     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ImportRundown\": Failed to load from data. Reason: %s"), *ErrorMessage.ToString())
1002   Завершает вызов без значения
1005 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ImportRundown\": No data was provided to import from. Either a filename or json data must be provided."))
```

<a id="sym-837334"></a>

## FAvaRundownServer::HandleExportRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1009 · function

```
void FAvaRundownServer::HandleExportRundown(const FAvaRundownExportRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1009–1052

```
1011 Объявляет — const UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1012 Если (!Rundown)
1014   Завершает вызов без значения
1017 Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
1019 Объявляет — FText ErrorMessage;
1022 Если (!InMessage.RundownFile.IsEmpty())
1024   Если (SaveRundownToJson(Rundown, *InMessage.RundownFile, ErrorMessage))
1026     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ExportRundown\": Rundown exported to \"%s\"."), *InMessage.RundownFile)
1029   Иначе
1031     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ExportRundown\": Failed to export rundown to \"%s\". Reason: %s"), *InMessage.RundownFile, *ErrorMessage.ToString())
1034   Завершает вызов без значения
1037 Объявляет — TArray<uint8> RundownDataAsBytes;
1038 Объявляет — FMemoryWriter Writer(RundownDataAsBytes);
1039 Если (SaveRundownToJson(Rundown, Writer, ErrorMessage))
1041   Объявляет — FAvaRundownExportedRundown* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownExportedRundown>();
1042   Записывает в ReplyMessage->RequestId значение InMessage.RequestId
1043   Записывает в ReplyMessage->Rundown значение InMessage.Rundown
1044   Вызывает UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString(RundownDataAsBytes, ReplyMessage->RundownData)
1045   Вызывает SendResponse(ReplyMessage, InContext->GetSender())
1047 Иначе
1049   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ExportRundown\": Failed to export rundown. Reason: %s"), *ErrorMessage.ToString())
```

<a id="sym-837335"></a>

## FAvaRundownServer::HandleSaveRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1054 · function

```
void FAvaRundownServer::HandleSaveRundown(const FAvaRundownSaveRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1054–1112

```
1056 Ветка препроцессора — #if WITH_EDITOR
1057   Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor ? GEditor->GetEditorSubsystem<UEditorAssetSubsystem>() : nullptr;
1059   Если (!EditorAssetSubsystem)
1061     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Saving assets is only available in editor mode."))
1063     Завершает вызов без значения
1066   Если (InMessage.Rundown.IsEmpty())
1068     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Rundown asset not specified."))
1070     Завершает вызов без значения
1073   Объявляет — const FSoftObjectPath RundownAssetPath(InMessage.Rundown);
1075   Если (!RundownAssetPath.IsValid())
1077     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Rundown asset path \"%s\" is not valid."), *InMessage.Rundown)
1079     Завершает вызов без значения
1082   Объявляет — UObject* FoundObject = RundownAssetPath.ResolveObject();
1084   Если (!FoundObject)
1086     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Rundown asset \"%s\" is not loaded."), *InMessage.Rundown)
1088     Завершает вызов без значения
1091   Объявляет — UAvaRundown* FoundRundown = Cast<UAvaRundown>(FoundObject);
1093   Если (!FoundRundown)
1095     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Asset path \"%s\" is loaded but is not a Rundown asset."), *InMessage.Rundown)
1097     Завершает вызов без значения
1100   Если (!EditorAssetSubsystem->SaveLoadedAsset(FoundRundown, InMessage.bOnlyIfIsDirty))
1102     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Unable to save asset \"%s\" to location \"%s\"."), *FoundRundown->GetName(), *RundownAssetPath.ToString())
1104     Завершает вызов без значения
1107   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Asset \"%s\" save to location \"%s\"."), *FoundRundown->GetName(), *RundownAssetPath.ToString())
1109   Ветка препроцессора — #else
1110     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Save rundown is not available in game build."))
```

<a id="sym-837336"></a>

## FAvaRundownServer::HandleGetPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1114 · function

```
void FAvaRundownServer::HandleGetPages(const FAvaRundownGetPages & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1114–1138

```
1116 Объявляет — const UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1117 Если (!Rundown)
1119   Завершает вызов без значения
1122 Объявляет — FAvaRundownPages* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPages>();
1123 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
1124 Вызывает ReplyMessage->Pages.Reserve(Rundown->GetInstancedPages().Pages.Num() + Rundown->GetTemplatePages().Pages.Num())
1125 Перебор — for (const FAvaRundownPage& Page : Rundown->GetInstancedPages().Pages)
1127   Объявляет — FAvaRundownPageInfo PageInfo = UE::AvaRundownServer::Private::GetPageInfo(Rundown, Page);
1128   Вызывает ReplyMessage->Pages.Add(MoveTemp(PageInfo))
1131 Перебор — for (const FAvaRundownPage& Page : Rundown->GetTemplatePages().Pages)
1133   Объявляет — FAvaRundownPageInfo PageInfo = UE::AvaRundownServer::Private::GetPageInfo(Rundown, Page);
1134   Вызывает ReplyMessage->Pages.Add(MoveTemp(PageInfo))
1137 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837337"></a>

## FAvaRundownServer::HandleCreatePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1140 · function

```
void FAvaRundownServer::HandleCreatePage(const FAvaRundownCreatePage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1140–1165

```
1143 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1144 Если (!Rundown)
1146   Завершает вызов без значения
1149 Объявляет — const FAvaRundownPage& Template = Rundown->GetPage(InMessage.TemplateId);
1150 Если (!Template.IsValidPage() || !Template.IsTemplate())
1152   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Template %d is not valid or is not a template"), InMessage.TemplateId)
1153   Завершает вызов без значения
1156 Объявляет — const int32 PageId = Rundown->AddPageFromTemplate(InMessage.TemplateId);
1157 Если (PageId != FAvaRundownPage::InvalidPageId)
1159   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Page %d Created from Template %d"), PageId, InMessage.TemplateId)
1161 Иначе
1163   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Failed to create a page from Template %d"), InMessage.TemplateId)
```

<a id="sym-837338"></a>

## FAvaRundownServer::HandleDeletePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1167 · function

```
void FAvaRundownServer::HandleDeletePage(const FAvaRundownDeletePage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1167–1190

```
1169 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1170 Если (!Rundown)
1172   Завершает вызов без значения
1175 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(InMessage.PageId);
1176 Если (!Page.IsValidPage())
1178   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("page %d is not valid"), InMessage.PageId)
1179   Завершает вызов без значения
1182 Если (Rundown->RemovePage(InMessage.PageId))
1184   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Page %d deleted"), InMessage.PageId)
1186 Иначе
1188   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("page %d can't be deleted"), InMessage.PageId)
```

<a id="sym-837339"></a>

## FAvaRundownServer::HandleDeleteTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1192 · function

```
void FAvaRundownServer::HandleDeleteTemplate(const FAvaRundownDeleteTemplate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1192–1228

```
1195 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1196 Если (!Rundown)
1198   Завершает вызов без значения
1201 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(InMessage.PageId);
1202 Если (!Page.IsValidPage())
1204   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("page %d is not valid"), InMessage.PageId)
1205   Завершает вызов без значения
1208 Если (!Page.IsTemplate())
1210   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("page %d is not a template"), InMessage.PageId)
1211   Завершает вызов без значения
1214 Если (!Page.GetInstancedIds().IsEmpty())
1216   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Template has instanced pages"), InMessage.PageId)
1217   Завершает вызов без значения
1220 Если (Rundown->RemovePage(InMessage.PageId))
1222   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Page template %d deleted"), InMessage.PageId)
1224 Иначе
1226   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Page template %d can't be deleted"), InMessage.PageId)
```

<a id="sym-837340"></a>

## FAvaRundownServer::HandleCreateTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1230 · function

```
void FAvaRundownServer::HandleCreateTemplate(const FAvaRundownCreateTemplate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1230–1270

```
1233 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1234 Если (!Rundown)
1236   Завершает вызов без значения
1239 Объявляет — const FAvaRundownPageIdGeneratorParams IdGeneratorParams(InMessage.IdGeneratorParams.ReferenceId, InMessage.IdGeneratorParams.Increment);
1240 Объявляет — const FString& AssetPath = InMessage.AssetPath;
1241 Объявляет — FString ErrorString;
1244 Объявляет — const int32 TemplateId = Rundown->AddTemplateInternal(IdGeneratorParams, [&AssetPath, &ErrorString](FAvaRundownPage& InNewTemplate) { if (!AssetPath.IsEmpty()) { constexpr bool bInReimportPage = true; // Ensures the asset is updated in the template. if (!InNewTemplate.UpdateAsset(AssetPath, bInReimportPage)) { ErrorString = FString::Printf(TEXT("asset \"%s\" is invalid"), *AssetPath); return false; } } return true; });
1258 Если (TemplateId != FAvaRundownPage::InvalidPageId)
1260   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Template %d Created"), TemplateId)
1262 Иначе
1262   Если (!ErrorString.IsEmpty())
1264     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Failed to create a new template: %s"), *ErrorString)
1266   Иначе
1268     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Failed to create a new template"))
```

<a id="sym-837341"></a>

## FAvaRundownServer::HandleCreateTemplate::__anon0ace472a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1245 · function

```
FAvaRundownServer::HandleCreateTemplate::__anon0ace472a0102(FAvaRundownPage& InNewTemplate)
```

Лямбда AST · строки 1245–1256

```
1244 Захват лямбды — [&AssetPath, &ErrorString]
1246 Если (!AssetPath.IsEmpty())
1248   Объявляет — constexpr bool bInReimportPage = true;
1249   Если (!InNewTemplate.UpdateAsset(AssetPath, bInReimportPage))
1251     Записывает в ErrorString значение FString::Printf(TEXT("asset \"%s\" is invalid"), *AssetPath)
1252     Возвращает false
1255 Возвращает true
```

<a id="sym-837342"></a>

## FAvaRundownServerErrorContext::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1277 · function

```
void FAvaRundownServerErrorContext::Serialize(const TCHAR * InText,ELogVerbosity::Type InVerbosity,const class FName & InCategory)
```

Передаёт управление Errors.Add с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 1277–1280

```
1279 Вызывает Errors.Add(InText)
```

<a id="sym-837343"></a>

## FAvaRundownServer::HandleCreateComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1283 · function

```
void FAvaRundownServer::HandleCreateComboTemplate(const FAvaRundownCreateComboTemplate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1283–1314

```
1286 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1287 Если (!Rundown)
1289   Завершает вызов без значения
1292 Объявляет — FAvaRundownServerErrorContext ErrorContext;
1293 Объявляет — const TArray<int32> TemplateIds = Rundown->ValidateTemplateIdsForComboTemplate(InMessage.CombinedTemplateIds, ErrorContext);
1295 Если (TemplateIds.Num() > 1)
1297   Объявляет — const FAvaRundownPageIdGeneratorParams IdGeneratorParams(InMessage.IdGeneratorParams.ReferenceId, InMessage.IdGeneratorParams.Increment);
1298   Объявляет — const int32 TemplateId = Rundown->AddComboTemplate(TemplateIds, IdGeneratorParams);
1300   Если (TemplateId != FAvaRundownPage::InvalidPageId)
1302     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Template %d Created"), TemplateId)
1304   Иначе
1306     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Failed to create a new combo template"))
1309 Иначе
1311   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Need at least 2 suitable templates to create a combo template: %s"), *FString::Join(ErrorContext.Errors, TEXT("; ")))
```

<a id="sym-837344"></a>

## FAvaRundownServer::HandleChangeTemplateBP

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1316 · function

```
void FAvaRundownServer::HandleChangeTemplateBP(const FAvaRundownChangeTemplateBP & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1316–1351

```
1319 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1320 Если (!Rundown)
1322   Завершает вызов без значения
1325 Объявляет — FAvaRundownPage& Page = Rundown->GetPage(InMessage.TemplateId);
1327 Если (!Page.IsValidPage())
1329   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Asset change of template failed: PageId %d is not a valid page."), InMessage.TemplateId)
1331   Завершает вызов без значения
1334 Если (!Page.IsTemplate())
1336   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Asset change of template failed: PageId %d is not a template."), InMessage.TemplateId)
1338   Завершает вызов без значения
1341 Если (Page.UpdateAsset(InMessage.AssetPath, InMessage.bReimport))
1343   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Asset change of template: %d to %s"), InMessage.TemplateId, *InMessage.AssetPath)
1344   Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, Page, EAvaRundownPageChanges::Blueprint)
1346 Иначе
1348   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Asset change of template: %d to %s failed."), InMessage.TemplateId, *InMessage.AssetPath)
```

<a id="sym-837345"></a>

## FAvaRundownServer::HandleGetPageDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1353 · function

```
void FAvaRundownServer::HandleGetPageDetails(const FAvaRundownGetPageDetails & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1353–1431

```
1355 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1356 Если (!Rundown)
1358   Завершает вызов без значения
1361 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(InMessage.PageId);
1362 Если (!Page.IsValidPage())
1364   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"PageDetails\" not available: PageId %d is invalid."), InMessage.PageId)
1365   Завершает вызов без значения
1368 Если (Page.GetAssetPath(Rundown).IsNull())
1370   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("Page has no asset selected"), InMessage.PageId)
1371   Завершает вызов без значения
1374 Если (InMessage.bLoadRemoteControlPreset)
1376   Объявляет — const TArray<FSoftObjectPath> AssetPaths = Page.GetAssetPaths(Rundown);
1378   Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
1380   Объявляет — FAvaRundownManagedInstanceHandles ManagedHandles = ManagedInstanceCache.GetManagedHandlesForPage(Rundown, Page);
1382   Если (!ManagedHandles.IsEmpty())
1384     Вызывает EditCommandContext.SaveCurrentRemoteControlPresetToPage(true)
1386     Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedHandles.Instances)
1394       Вызывает Page.GetRemoteControlValues().ApplyControllerValuesToRemoteControlPreset(ManagedInstance->GetRemoteControlPreset(), true)
1395       Вызывает Page.GetRemoteControlValues().ApplyEntityValuesToRemoteControlPreset(ManagedInstance->GetRemoteControlPreset())
1398       Вызывает FAvaRemoteControlUtils::RegisterRemoteControlPreset(ManagedInstance->GetRemoteControlPreset(), /*bInEnsureUniqueId*/ true)
1402     Записывает в EditCommandContext.ManagedPageId значение InMessage.PageId
1403     Записывает в EditCommandContext.ManagedHandles значение MoveTemp(ManagedHandles)
1407 Объявляет — FAvaRundownPageDetails* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownPageDetails>();
1408 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
1409 Записывает в ReplyMessage->Rundown значение InMessage.Rundown
1410 Записывает в ReplyMessage->PageInfo значение UE::AvaRundownServer::Private::GetPageInfo(Rundown, Page)
1411 Записывает в ReplyMessage->RemoteControlValues значение Page.GetRemoteControlValues()
1413 Если (InMessage.bLoadRemoteControlPreset)
1415   Вызывает ReplyMessage->RemoteControlPresetNames.Reserve(EditCommandContext.ManagedHandles.Num())
1416   Вызывает ReplyMessage->RemoteControlPresetIds.Reserve(EditCommandContext.ManagedHandles.Num())
1418   Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : EditCommandContext.ManagedHandles.Instances)
1420     Если (ManagedInstance->GetRemoteControlPreset())
1422       Вызывает ReplyMessage->RemoteControlPresetNames.Add(ManagedInstance->GetRemoteControlPreset()->GetPresetName().ToString())
1423       Вызывает ReplyMessage->RemoteControlPresetIds.Add(ManagedInstance->GetRemoteControlPreset()->GetPresetId().ToString())
1427   Записывает в ReplyMessage->RemoteControlPresetName значение !ReplyMessage->RemoteControlPresetNames.IsEmpty() ? ReplyMessage->RemoteControlPresetNames[0] : FString()
1428   Записывает в ReplyMessage->RemoteControlPresetId значение !ReplyMessage->RemoteControlPresetIds.IsEmpty() ? ReplyMessage->RemoteControlPresetIds[0] : FString()
1430 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837346"></a>

## FAvaRundownServer::HandleChangePageChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1433 · function

```
void FAvaRundownServer::HandleChangePageChannel(const FAvaRundownPageChangeChannel & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1433–1473

```
1436 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1437 Если (InMessage.ChannelName.IsEmpty())
1439   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("No Channel Name Provided"))
1440   Завершает вызов без значения
1443 Объявляет — const FName ChannelName(InMessage.ChannelName);
1444 Объявляет — const FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
1445 Если (!Channel.IsValidChannel())
1447   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("%s is not a valid channel"), *ChannelName.ToString())
1448   Завершает вызов без значения
1451 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1452 Если (!Rundown)
1454   Завершает вызов без значения
1457 Объявляет — FAvaRundownPage& Page = Rundown->GetPage(InMessage.PageId);
1458 Если (!Page.IsValidPage())
1460   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("PageId %d is invalid."), InMessage.PageId)
1461   Завершает вызов без значения
1464 Если (Page.GetChannelName() == ChannelName)
1466   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Same Channel Selected"), InMessage.PageId)
1467   Завершает вызов без значения
1470 Вызывает Page.SetChannelName(ChannelName)
1471 Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, Page, EAvaRundownPageChanges::Channel)
1472 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Channel changed"))
```

<a id="sym-837347"></a>

## FAvaRundownServer::HandleChangePageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1475 · function

```
void FAvaRundownServer::HandleChangePageName(const FAvaRundownChangePageName & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1475–1503

```
1477 Объявляет — UAvaRundown* Rundown = GetOrLoadRundownForEdit(InContext->GetSender(), InMessage.RequestId, InMessage.Rundown);
1478 Если (!Rundown)
1480   Завершает вызов без значения
1483 Объявляет — FAvaRundownPage& Page = Rundown->GetPage(InMessage.PageId);
1484 Если (!Page.IsValidPage())
1486   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("PageId %d is invalid."), InMessage.PageId)
1487   Завершает вызов без значения
1490 Если (InMessage.bSetFriendlyName)
1492   Вызывает Page.RenameFriendlyName(InMessage.PageName)
1493   Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, Page, EAvaRundownPageChanges::FriendlyName)
1495 Иначе
1497   Вызывает Page.Rename(InMessage.PageName)
1498   Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, Page, EAvaRundownPageChanges::Name)
1501 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("Page %d Name Changed to \"%s\""), InMessage.PageId, *InMessage.PageName)
```

<a id="sym-837348"></a>

## FAvaRundownServer::HandleUpdatePageFromRCP

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1505 · function

```
void FAvaRundownServer::HandleUpdatePageFromRCP(const FAvaRundownUpdatePageFromRCP & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1505–1515

```
1508 Вызывает EditCommandContext.SaveCurrentRemoteControlPresetToPage(InMessage.bUnregister)
1509 Если (InMessage.bUnregister)
1511   Записывает в EditCommandContext.ManagedPageId значение FAvaRundownPage::InvalidPageId
1512   Вызывает EditCommandContext.ManagedHandles.Reset()
1514 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"UpdatePageFromRCP\" Ok."))
```

<a id="sym-837349"></a>

## FAvaRundownServer::HandlePageAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1517 · function

```
void FAvaRundownServer::HandlePageAction(const FAvaRundownPageAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1517–1521

```
1519 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
1520 Вызывает HandlePageActions(RequestInfo, {InMessage.PageId}, false, FName(), InMessage.Action)
```

<a id="sym-837350"></a>

## FAvaRundownServer::HandlePagePreviewAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1523 · function

```
void FAvaRundownServer::HandlePagePreviewAction(const FAvaRundownPagePreviewAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1523–1528

```
1526 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
1527 Вызывает HandlePageActions(RequestInfo, {InMessage.PageId}, true, FName(InMessage.PreviewChannelName), InMessage.Action)
```

<a id="sym-837351"></a>

## FAvaRundownServer::HandlePageActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1530 · function

```
void FAvaRundownServer::HandlePageActions(const FAvaRundownPageActions & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1530–1534

```
1532 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
1533 Вызывает HandlePageActions(RequestInfo, InMessage.PageIds, false, FName(), InMessage.Action)
```

<a id="sym-837352"></a>

## FAvaRundownServer::HandlePagePreviewActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1536 · function

```
void FAvaRundownServer::HandlePagePreviewActions(const FAvaRundownPagePreviewActions & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1536–1541

```
1539 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
1540 Вызывает HandlePageActions(RequestInfo, InMessage.PageIds, true, FName(InMessage.PreviewChannelName), InMessage.Action)
```

<a id="sym-837353"></a>

## FAvaRundownServer::HandleTransitionAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1543 · function

```
void FAvaRundownServer::HandleTransitionAction(const FAvaRundownTransitionAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1543–1616

```
1545 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
1546 Объявляет — const FName ActionName = StaticEnum<EAvaRundownTransitionActions>()->GetNameByValue((int64)InMessage.Action);
1548 Объявляет — bool bSuccess = false;
1549 Объявляет — FString FailureReason;
1552 Объявляет — auto HandleCommandResponse = [this, &RequestInfo, &bSuccess, &FailureReason, ActionName]() { if (bSuccess) { SendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Log, TEXT("Transition Action \"%s\": Ok."), *ActionName.ToString()); } else if (!FailureReason.IsEmpty()) { LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Action \"%s\" Failed. Reason: %s"), *ActionName.ToString(), *FailureReason); } else { LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Action \"%s\" Failed."), *ActionName.ToString()); } };
1571 Объявляет — UAvaRundown* Rundown = PlaybackCommandContext.GetCurrentRundown();
1573 Если (!Rundown)
1575   Записывает в FailureReason значение TEXT("no rundown currently loaded for playback.")
1576   Вызывает HandleCommandResponse()
1577   Завершает вызов без значения
1581 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1582 Если (InMessage.ChannelName.IsEmpty())
1584   Записывает в FailureReason значение TEXT("No Channel Name Provided")
1585   Вызывает HandleCommandResponse()
1586   Завершает вызов без значения
1589 Объявляет — const FName ChannelName(InMessage.ChannelName);
1590 Объявляет — const FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
1591 Если (!Channel.IsValidChannel())
1593   Записывает в FailureReason значение FString::Printf(TEXT("\"%s\" is not a valid channel"), *ChannelName.ToString())
1594   Вызывает HandleCommandResponse()
1595   Завершает вызов без значения
1598 Если (InMessage.Action == EAvaRundownTransitionActions::ForceStop)
1600   Объявляет — const int32 NumTransitions = Rundown->StopPageTransitionsForChannel(ChannelName);
1601   Если (NumTransitions > 0)
1603     Записывает в bSuccess значение true
1605   Иначе
1607     Записывает в FailureReason значение TEXT("No Transitions were stopped")
1610 Иначе
1612   Записывает в FailureReason значение TEXT("Invalid action")
1615 Вызывает HandleCommandResponse()
```

<a id="sym-837354"></a>

## FAvaRundownServer::HandleTransitionAction::__anon0ace472a0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1553 · function

```
FAvaRundownServer::HandleTransitionAction::__anon0ace472a0202()
```

Лямбда AST · строки 1553–1569

```
1552 Захват лямбды — [this, &RequestInfo, &bSuccess, &FailureReason, ActionName]
1554 Если (bSuccess)
1556   Вызывает SendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Log, TEXT("Transition Action \"%s\": Ok."), *ActionName.ToString())
1559 Иначе
1559   Если (!FailureReason.IsEmpty())
1561     Вызывает LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Action \"%s\" Failed. Reason: %s"), *ActionName.ToString(), *FailureReason)
1564   Иначе
1566     Вызывает LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Action \"%s\" Failed."), *ActionName.ToString())
```

<a id="sym-837355"></a>

## FAvaRundownServer::HandleTransitionLayerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1618 · function

```
void FAvaRundownServer::HandleTransitionLayerAction(const FAvaRundownTransitionLayerAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1618–1731

```
1620 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
1622 Объявляет — const FName ActionName = StaticEnum<EAvaRundownTransitionLayerActions>()->GetNameByValue((int64)InMessage.Action);
1624 Объявляет — bool bSuccess = false;
1625 Объявляет — FString FailureReason;
1628 Объявляет — auto HandleCommandResponse = [this, &RequestInfo, &bSuccess, &FailureReason, ActionName]() { if (bSuccess) { SendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Log, TEXT("Transition Layer Action \"%s\": Ok."), *ActionName.ToString()); } else if (!FailureReason.IsEmpty()) { LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Layer Action \"%s\" Failed. Reason: %s"), *ActionName.ToString(), *FailureReason); } else { LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Layer Action \"%s\" Failed."), *ActionName.ToString()); } };
1647 Объявляет — UAvaRundown* Rundown = PlaybackCommandContext.GetCurrentRundown();
1649 Если (!Rundown)
1651   Записывает в FailureReason значение TEXT("no rundown currently loaded for playback.")
1652   Вызывает HandleCommandResponse()
1653   Завершает вызов без значения
1657 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1658 Если (InMessage.ChannelName.IsEmpty())
1660   Записывает в FailureReason значение TEXT("No Channel Name Provided")
1661   Вызывает HandleCommandResponse()
1662   Завершает вызов без значения
1665 Объявляет — const FName ChannelName(InMessage.ChannelName);
1666 Объявляет — const FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
1667 Если (!Channel.IsValidChannel())
1669   Записывает в FailureReason значение FString::Printf(TEXT("\"%s\" is not a valid channel"), *ChannelName.ToString())
1670   Вызывает HandleCommandResponse()
1671   Завершает вызов без значения
1674 Если (InMessage.Action == EAvaRundownTransitionLayerActions::Stop || InMessage.Action == EAvaRundownTransitionLayerActions::ForceStop)
1678   Объявляет — TArray<FAvaTagHandle> Layers;
1679   Вызывает Layers.Reserve(InMessage.LayerNames.Num())
1681   Перебор — for (UAvaRundownPagePlayer* PagePlayer : Rundown->GetPagePlayers())
1683     Если (PagePlayer->ChannelFName != ChannelName)
1685       Переходит к следующей итерации — continue;
1688     Вызывает PagePlayer->ForEachInstancePlayer([&Layers, &LayerNames = InMessage.LayerNames](UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { const FString LayerName = InInstancePlayer->TransitionLayer.ToString(); if (LayerNames.Contains(LayerName)) { const bool bAlreadyAdded = Layers.ContainsByPredicate([&OtherTagHandle = InInstancePlayer->TransitionLayer](const FAvaTagHandle& InTagHandle) { return InTagHandle.MatchesExact(OtherTagHandle); }); if (!bAlreadyAdded) { Layers.Add(InInstancePlayer->TransitionLayer); } } })
1705   Если (Layers.IsEmpty())
1707     Записывает в FailureReason значение TEXT("No playing layers corresponding to given layer names were found.")
1709   Иначе
1711     Объявляет — EAvaRundownPageStopOptions StopOptions = InMessage.Action == EAvaRundownTransitionLayerActions::ForceStop ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default;
1714     Объявляет — const TArray<int32> StoppedPages = Rundown->StopLayers(ChannelName, Layers, StopOptions);
1715     Если (StoppedPages.Num() > 0)
1717       Записывает в bSuccess значение true
1719     Иначе
1721       Записывает в FailureReason значение TEXT("No Pages were stopped")
1725 Иначе
1727   Записывает в FailureReason значение TEXT("Invalid action")
1730 Вызывает HandleCommandResponse()
```

<a id="sym-837356"></a>

## FAvaRundownServer::HandleTransitionLayerAction::__anon0ace472a0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1629 · function

```
FAvaRundownServer::HandleTransitionLayerAction::__anon0ace472a0302()
```

Лямбда AST · строки 1629–1645

```
1628 Захват лямбды — [this, &RequestInfo, &bSuccess, &FailureReason, ActionName]
1630 Если (bSuccess)
1632   Вызывает SendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Log, TEXT("Transition Layer Action \"%s\": Ok."), *ActionName.ToString())
1635 Иначе
1635   Если (!FailureReason.IsEmpty())
1637     Вызывает LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Layer Action \"%s\" Failed. Reason: %s"), *ActionName.ToString(), *FailureReason)
1640   Иначе
1642     Вызывает LogAndSendMessage(RequestInfo.Sender, RequestInfo.RequestId, ELogVerbosity::Error, TEXT("Transition Layer Action \"%s\" Failed."), *ActionName.ToString())
```

<a id="sym-837357"></a>

## FAvaRundownServer::HandleTransitionLayerAction::__anon0ace472a0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1689 · function

```
FAvaRundownServer::HandleTransitionLayerAction::__anon0ace472a0402(UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 1689–1702

```
1688 Захват лямбды — [&Layers, &LayerNames = InMessage.LayerNames]
1690 Объявляет — const FString LayerName = InInstancePlayer->TransitionLayer.ToString();
1691 Если (LayerNames.Contains(LayerName))
1693   Объявляет — const bool bAlreadyAdded = Layers.ContainsByPredicate([&OtherTagHandle = InInstancePlayer->TransitionLayer](const FAvaTagHandle& InTagHandle) { return InTagHandle.MatchesExact(OtherTagHandle); });
1697   Если (!bAlreadyAdded)
1699     Вызывает Layers.Add(InInstancePlayer->TransitionLayer)
```

<a id="sym-837358"></a>

## FAvaRundownServer::HandleTransitionLayerAction::__anon0ace472a0402::__anon0ace472a0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1694 · function

```
FAvaRundownServer::HandleTransitionLayerAction::__anon0ace472a0402::__anon0ace472a0502(const FAvaTagHandle& InTagHandle)
```

Лямбда AST · строки 1694–1696

```
1693 Захват лямбды — [&OtherTagHandle = InInstancePlayer->TransitionLayer]
1695 Возвращает InTagHandle.MatchesExact(OtherTagHandle)
```

<a id="sym-837359"></a>

## FAvaRundownServer::HandleGetProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1733 · function

```
void FAvaRundownServer::HandleGetProfiles(const FAvaRundownGetProfiles & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1733–1745

```
1735 Объявляет — const UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1736 Объявляет — FAvaRundownProfiles* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownProfiles>();
1737 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
1738 Вызывает ReplyMessage->Profiles.Reserve(Broadcast.GetProfiles().Num())
1739 Перебор — for (const TPair<FName, FAvaBroadcastProfile>& Profile : Broadcast.GetProfiles())
1741   Вызывает ReplyMessage->Profiles.Add(Profile.Key.ToString())
1743 Записывает в ReplyMessage->CurrentProfile значение Broadcast.GetCurrentProfileName().ToString()
1744 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837360"></a>

## FAvaRundownServer::HandleCreateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1747 · function

```
void FAvaRundownServer::HandleCreateProfile(const FAvaRundownCreateProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1747–1762

```
1749 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1750 Объявляет — const FName ProfileName(InMessage.ProfileName);
1752 Если (Broadcast.GetProfile(ProfileName).IsValidProfile())
1754   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"CreateProfile\" Failed. Reason: Profile \"%s\" already exist."), *InMessage.ProfileName)
1756   Завершает вызов без значения
1759 Вызывает Broadcast.CreateProfile(ProfileName, InMessage.bMakeCurrent)
1760 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"CreateProfile\" Profile \"%s\" created."), *InMessage.ProfileName)
```

<a id="sym-837361"></a>

## FAvaRundownServer::HandleDuplicateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1764 · function

```
void FAvaRundownServer::HandleDuplicateProfile(const FAvaRundownDuplicateProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1764–1800

```
1766 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1767 Объявляет — const FName SourceProfileName(InMessage.SourceProfileName);
1768 Объявляет — const FName NewProfileName(InMessage.NewProfileName);
1770 Если (!Broadcast.GetProfile(SourceProfileName).IsValidProfile())
1772   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DuplicateProfile\" Failed. Reason: Source Profile \"%s\" does not exist."), *InMessage.SourceProfileName)
1774   Завершает вызов без значения
1777 Если (Broadcast.GetProfile(NewProfileName).IsValidProfile())
1779   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DuplicateProfile\" Failed. Reason: Destination Profile \"%s\" already exist."), *InMessage.NewProfileName)
1781   Завершает вызов без значения
1784 Если (NewProfileName.IsNone())
1786   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DuplicateProfile\" Failed. Reason: Destination Profile Name is empty."))
1788   Завершает вызов без значения
1791 Если (!Broadcast.DuplicateProfile(NewProfileName, SourceProfileName, InMessage.bMakeCurrent))
1793   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DuplicateProfile\" Failed to duplicate \"%s\" from \"%s\" (Reason unknown)."), *InMessage.NewProfileName, *InMessage.SourceProfileName)
1795   Завершает вызов без значения
1798 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"DuplicateProfile\" Profile \"%s\" duplicated from \"%s\"."), *InMessage.NewProfileName, *InMessage.SourceProfileName)
```

<a id="sym-837362"></a>

## FAvaRundownServer::HandleRenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1802 · function

```
void FAvaRundownServer::HandleRenameProfile(const FAvaRundownRenameProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1802–1828

```
1804 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1805 Объявляет — const FName OldProfileName(InMessage.OldProfileName);
1806 Объявляет — const FName NewProfileName(InMessage.NewProfileName);
1807 Объявляет — FText FailReason;
1810 Если (!Broadcast.GetProfile(OldProfileName).IsValidProfile())
1812   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RenameProfile\" Failed. Reason: Profile \"%s\" does not exist."), *InMessage.OldProfileName)
1814   Завершает вызов без значения
1817 Если (!Broadcast.CanRenameProfile(OldProfileName, NewProfileName, &FailReason))
1819   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RenameProfile\" Failed to rename profile \"%s\" to \"%s\". Reason: %s."), *InMessage.OldProfileName, *InMessage.NewProfileName, *FailReason.ToString())
1822   Завершает вызов без значения
1825 Вызывает Broadcast.RenameProfile(OldProfileName, NewProfileName)
1826 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"RenameProfile\" Profile \"%s\" renamed to \"%s\"."), *InMessage.OldProfileName, *InMessage.NewProfileName)
```

<a id="sym-837363"></a>

## FAvaRundownServer::HandleDeleteProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1830 · function

```
void FAvaRundownServer::HandleDeleteProfile(const FAvaRundownDeleteProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1830–1859

```
1832 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1833 Объявляет — const FName ProfileName(InMessage.ProfileName);
1835 Если (!Broadcast.GetProfile(ProfileName).IsValidProfile())
1837   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteProfile\" Failed. Reason: Profile \"%s\" does not exist."), *InMessage.ProfileName)
1839   Завершает вызов без значения
1842 Если (Broadcast.GetCurrentProfileName() == ProfileName)
1844   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteProfile\" Failed. Reason: Profile \"%s\" is the currently active profile and can't be deleted."), *InMessage.ProfileName)
1846   Завершает вызов без значения
1850 Если (!Broadcast.RemoveProfile(ProfileName))
1852   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"DeleteProfile\" Failed to delete profile \"%s\" (Reason unknown)."), *InMessage.ProfileName)
1854   Завершает вызов без значения
1857 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"DeleteProfile\" Profile \"%s\" deleted."), *InMessage.ProfileName)
```

<a id="sym-837364"></a>

## FAvaRundownServer::HandleSetCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1861 · function

```
void FAvaRundownServer::HandleSetCurrentProfile(const FAvaRundownSetCurrentProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1861–1889

```
1863 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1864 Объявляет — const FName ProfileName(InMessage.ProfileName);
1866 Если (Broadcast.IsBroadcastingAnyChannel())
1868   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"SetCurrentProfile\" Failed. Reason: Channels are currently broadcasting."))
1870   Завершает вызов без значения
1873 Если (!Broadcast.GetProfile(ProfileName).IsValidProfile())
1875   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"SetCurrentProfile\" Failed. Reason: Profile \"%s\" does not exist."), *InMessage.ProfileName)
1877   Завершает вызов без значения
1880 Если (!Broadcast.SetCurrentProfile(ProfileName))
1882   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"SetCurrentProfile\" Failed to set current profile \"%s\" (Reason unknown)."), *InMessage.ProfileName)
1884   Завершает вызов без значения
1887 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"SetCurrentProfile\" Profile \"%s\" is current."), *InMessage.ProfileName)
```

<a id="sym-837365"></a>

## FAvaRundownServer::HandleGetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1891 · function

```
void FAvaRundownServer::HandleGetChannel(const FAvaRundownGetChannel & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1891–1908

```
1893 Объявляет — const FName ChannelName(InMessage.ChannelName);
1895 Объявляет — const UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1896 Объявляет — const FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
1898 Если (!Channel.IsValidChannel())
1900   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"GetChannel\" Channel \"%s\" not found."), *InMessage.ChannelName)
1901   Завершает вызов без значения
1904 Объявляет — FAvaRundownChannelResponse* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownChannelResponse>();
1905 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
1906 Записывает в ReplyMessage->Channel значение UE::AvaRundownServer::Private::SerializeChannel(Channel)
1907 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837366"></a>

## FAvaRundownServer::HandleGetChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1910 · function

```
void FAvaRundownServer::HandleGetChannels(const FAvaRundownGetChannels & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1910–1926

```
1912 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1913 Объявляет — FAvaRundownChannels* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownChannels>();
1914 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
1916 Объявляет — const TArray<FAvaBroadcastOutputChannel*>& Channels = Broadcast.GetCurrentProfile().GetChannels();
1917 Вызывает ReplyMessage->Channels.Reserve(Channels.Num())
1919 Перебор — for (const FAvaBroadcastOutputChannel* OutputChannel : Channels)
1921   Объявляет — FAvaRundownChannel Channel = UE::AvaRundownServer::Private::SerializeChannel(*OutputChannel);
1922   Вызывает ReplyMessage->Channels.Push(MoveTemp(Channel))
1925 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837367"></a>

## FAvaRundownServer::HandleChannelAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1928 · function

```
void FAvaRundownServer::HandleChannelAction(const FAvaRundownChannelAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1928–1979

```
1930 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1931 Если (InMessage.Action == EAvaRundownChannelActions::Start)
1933   Если (InMessage.ChannelName.IsEmpty())
1935     Вызывает Broadcast.StartBroadcast()
1936     Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ChannelAction\" Ok."))
1938   Иначе
1940     Объявляет — const FName ChannelName(InMessage.ChannelName);
1941     Объявляет — FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannelMutable(ChannelName);
1942     Если (Channel.IsValidChannel())
1944       Вызывает Channel.StartChannelBroadcast()
1945       Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ChannelAction\" Ok."))
1947     Иначе
1949       Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelAction\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
1953 Иначе
1953   Если (InMessage.Action == EAvaRundownChannelActions::Stop)
1955     Если (InMessage.ChannelName.IsEmpty())
1957       Вызывает Broadcast.StopBroadcast()
1958       Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ChannelAction\" Ok."))
1960     Иначе
1962       Объявляет — const FName ChannelName(InMessage.ChannelName);
1963       Объявляет — FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannelMutable(ChannelName);
1964       Если (Channel.IsValidChannel())
1966         Вызывает Channel.StopChannelBroadcast()
1967         Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ChannelAction\" Ok."))
1969       Иначе
1971         Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelAction\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
1975   Иначе
1977     Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelAction\" Failed. Reason: Invalid Action (must be \"Start\" or \"Stop\"."))
```

<a id="sym-837368"></a>

## FAvaRundownServer::HandleGetChannelImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 1981 · function

```
void FAvaRundownServer::HandleGetChannelImage(const FAvaRundownGetChannelImage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 1981–2056

```
1983 Если (InMessage.ChannelName.IsEmpty())
1985   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"GetChannelImage\" Failed. Reason: Invalid ChannelName."))
1986   Завершает вызов без значения
1989 Объявляет — const FName ChannelName(InMessage.ChannelName);
1990 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(ChannelName);
1992 Если (!Channel.IsValidChannel())
1994   Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"GetChannelImage\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
1995   Завершает вызов без значения
1998 Объявляет — const FRequestInfo RequestInfo = {InMessage.RequestId, InContext->GetSender()};
2000 Объявляет — UTextureRenderTarget2D* ChannelRenderTarget = Channel.GetCurrentRenderTarget(true);
2003 Объявляет — TSharedPtr<FChannelImage> ChannelImage;
2004 Если (AvailableChannelImages.Num() > 0)
2006   Записывает в ChannelImage значение AvailableChannelImages.Pop()
2008 Иначе
2010   Записывает в ChannelImage значение MakeShared<FChannelImage>()
2013 Если (ChannelRenderTarget->GetFormat() != PF_B8G8R8A8)
2015   Вызывает ChannelImage->UpdateRenderTarget(ChannelRenderTarget->SizeX, ChannelRenderTarget->SizeY, PF_B8G8R8A8, ChannelRenderTarget->ClearColor)
2017 Иначе
2019   Вызывает ChannelImage->RenderTarget.Reset()
2022 Объявляет — TWeakPtr<FAvaRundownServer> WeakRundownServer(SharedThis(this));
2025 Вызывает ENQUEUE_RENDER_COMMAND(FAvaConvertChannelImage)( [ChannelRenderTarget, ChannelImage, RequestInfo, WeakRundownServer](FRHICommandListImmediate& RHICmdList) { FRHITexture* SourceRHI = ChannelRenderTarget->GetResource()->GetTexture2DRHI(); FRHITexture* ReadbackRHI = SourceRHI; // Convert if needed. if (ChannelImage->RenderTarget.IsValid()) { FRHITexture* DestinationRHI = ChannelImage->RenderTarget->GetResource()->GetTexture2DRHI(); UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(RHICmdList, SourceRHI, DestinationRHI); ReadbackRHI = DestinationRHI; } // Reading Render Target pixels in the render thread to avoid a flush render commands. const FReadSurfaceDataFlags ReadDataFlags(RCM_UNorm, CubeFace_MAX); const FIntRect SourceRect = FIntRect(0, 0, ChannelRenderTarget->SizeX, ChannelRenderTarget->SizeY); ChannelImage->UpdateRawPixels(SourceRect.Width(), SourceRect.Height()); RHICmdList.ReadSurfaceData(ReadbackRHI, SourceRect, ChannelImage->RawPixels, ReadDataFlags); // When the converted render target is ready, we resume the work in the game thread. AsyncTask(ENamedThreads::GameThread, [WeakRundownServer, RequestInfo, ChannelImage]() { if (const TSharedPtr<FAvaRundownServer> RundownServer = WeakRundownServer.Pin()) { RundownServer->FinishGetChannelImage(RequestInfo, ChannelImage); } }); })
```

<a id="sym-837369"></a>

## FAvaRundownServer::HandleGetChannelImage::__anon0ace472a0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2027 · function

```
FAvaRundownServer::HandleGetChannelImage::__anon0ace472a0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2027–2055

```
2026 Захват лямбды — [ChannelRenderTarget, ChannelImage, RequestInfo, WeakRundownServer]
2028 Объявляет — FRHITexture* SourceRHI = ChannelRenderTarget->GetResource()->GetTexture2DRHI();
2029 Объявляет — FRHITexture* ReadbackRHI = SourceRHI;
2032 Если (ChannelImage->RenderTarget.IsValid())
2034   Объявляет — FRHITexture* DestinationRHI = ChannelImage->RenderTarget->GetResource()->GetTexture2DRHI();
2035   Вызывает UE::AvaBroadcastRenderTargetMediaUtils::CopyTexture(RHICmdList, SourceRHI, DestinationRHI)
2036   Записывает в ReadbackRHI значение DestinationRHI
2040 Объявляет — const FReadSurfaceDataFlags ReadDataFlags(RCM_UNorm, CubeFace_MAX);
2041 Объявляет — const FIntRect SourceRect = FIntRect(0, 0, ChannelRenderTarget->SizeX, ChannelRenderTarget->SizeY);
2043 Вызывает ChannelImage->UpdateRawPixels(SourceRect.Width(), SourceRect.Height())
2045 Вызывает RHICmdList.ReadSurfaceData(ReadbackRHI, SourceRect, ChannelImage->RawPixels, ReadDataFlags)
2048 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakRundownServer, RequestInfo, ChannelImage]() { if (const TSharedPtr<FAvaRundownServer> RundownServer = WeakRundownServer.Pin()) { RundownServer->FinishGetChannelImage(RequestInfo, ChannelImage); } })
```

<a id="sym-837370"></a>

## FAvaRundownServer::HandleGetChannelImage::__anon0ace472a0602::__anon0ace472a0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2049 · function

```
FAvaRundownServer::HandleGetChannelImage::__anon0ace472a0602::__anon0ace472a0702()
```

Лямбда AST · строки 2049–2054

```
2048 Захват лямбды — [WeakRundownServer, RequestInfo, ChannelImage]
2050 Если (const TSharedPtr<FAvaRundownServer> RundownServer = WeakRundownServer.Pin())
2052   Вызывает RundownServer->FinishGetChannelImage(RequestInfo, ChannelImage)
```

<a id="sym-837371"></a>

## FAvaRundownServer::HandleChannelEditAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2058 · function

```
void FAvaRundownServer::HandleChannelEditAction(const FAvaRundownChannelEditAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2058–2102

```
2060 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2062 Если (InMessage.ChannelName.IsEmpty())
2064   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelEditAction\" Failed. Reason: Empty Channel Name."))
2066   Завершает вызов без значения
2069 Объявляет — const FName ChannelName(InMessage.ChannelName);
2071 Если (InMessage.Action == EAvaRundownChannelEditActions::Add)
2073   Если (Broadcast.GetCurrentProfile().GetChannel(ChannelName).IsValidChannel())
2075     Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelEditAction\" Add Failed. Reason: Channel \"%s\" already exist."), *ChannelName.ToString())
2077     Завершает вызов без значения
2080   Вызывает Broadcast.GetCurrentProfile().AddChannel(ChannelName)
2081   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ChannelEditAction\" Add Channel %s succeeded."), *ChannelName.ToString())
2083   Завершает вызов без значения
2086 Если (InMessage.Action == EAvaRundownChannelEditActions::Remove)
2088   Если (!Broadcast.GetCurrentProfile().RemoveChannel(ChannelName))
2090     Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelEditAction\" Remove Failed. Reason: Channel \"%s\" didn't exist in profile."), *ChannelName.ToString())
2092     Завершает вызов без значения
2095   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"ChannelEditAction\" Remove Channel %s succeeded."), *ChannelName.ToString())
2097   Завершает вызов без значения
2100 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelEditAction\" Failed. Reason: Unknown action."))
```

<a id="sym-837372"></a>

## FAvaRundownServer::HandleRenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2104 · function

```
void FAvaRundownServer::HandleRenameChannel(const FAvaRundownRenameChannel & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2104–2141

```
2106 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2107 Объявляет — const FName OldChannelName(InMessage.OldChannelName);
2108 Объявляет — const FName NewChannelName(InMessage.NewChannelName);
2110 Если (InMessage.NewChannelName.IsEmpty())
2112   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"ChannelEditAction\" Failed. Reason: Empty New Channel Name."))
2114   Завершает вызов без значения
2117 Если (!Broadcast.GetCurrentProfile().GetChannel(OldChannelName).IsValidChannel())
2119   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RenameChannel\" Failed. Reason: Channel \"%s\" does not exist."), *OldChannelName.ToString())
2121   Завершает вызов без значения
2124 Если (Broadcast.GetCurrentProfile().GetChannel(NewChannelName).IsValidChannel())
2126   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RenameChannel\" Failed. Reason: Channel \"%s\" already exist."), *NewChannelName.ToString())
2128   Завершает вызов без значения
2131 Объявляет — FText ErrorMessage;
2132 Если (!Broadcast.RenameChannel(OldChannelName, NewChannelName, ErrorMessage))
2134   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RenameChannel\" Failed to rename channel \"%s\" to \"%s\". Reason: %s"), *OldChannelName.ToString(), *NewChannelName.ToString(), *ErrorMessage.ToString())
2136   Завершает вызов без значения
2139 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"RenameChannel\" Channel \"%s\" rename to \"%s\"."), *OldChannelName.ToString(), *NewChannelName.ToString())
```

<a id="sym-837373"></a>

## FAvaRundownServer::HandleAddChannelDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2143 · function

```
void FAvaRundownServer::HandleAddChannelDevice(const FAvaRundownAddChannelDevice & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2143–2199

```
2145 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2146 Если (InMessage.ChannelName.IsEmpty() || InMessage.MediaOutputName.IsEmpty())
2148   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"AddChannelDevice\" Failed. Reason: One or more Empty Parameters."))
2149   Завершает вызов без значения
2152 Объявляет — const FName ChannelName(InMessage.ChannelName);
2153 Объявляет — const FAvaBroadcastOutputChannel& OutputChannel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
2154 Если (!OutputChannel.IsValidChannel())
2156   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"AddChannelDevice\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
2157   Завершает вызов без значения
2160 Если (OutputChannel.GetState() == EAvaBroadcastChannelState::Live)
2162   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"AddChannelDevice\" Failed. Reason: Channel is Live."), *InMessage.ChannelName)
2163   Завершает вызов без значения
2178 Объявляет — const FAvaOutputTreeItemPtr OutputDevices = MakeShared<FAvaBroadcastOutputRootItem>();
2179 Объявляет — IAvaBroadcastOutputTreeItem::FRefreshChildrenParams RefreshDevicesParams;
2180 Записывает в RefreshDevicesParams.bShowAllMediaOutputClasses значение true
2181 Вызывает FAvaBroadcastOutputTreeItem::RefreshTree(OutputDevices, RefreshDevicesParams)
2182 Объявляет — FAvaOutputTreeItemPtr TreeItem = UE::AvaRundownServer::Private::RecursiveFindOutputTreeItem(OutputDevices, InMessage.MediaOutputName);
2184 Если (!TreeItem.IsValid())
2186   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"AddChannelDevice\" Failed. Reason: Invalid Device \"%s\"."), *InMessage.MediaOutputName)
2187   Завершает вызов без значения
2190 Объявляет — const FAvaBroadcastMediaOutputInfo OutputInfo;
2191 Объявляет — const UMediaOutput* OutputDevice = TreeItem->AddMediaOutputToChannel(OutputChannel.GetChannelName(), OutputInfo);
2193 Если (InMessage.bSaveBroadcast)
2195   Вызывает Broadcast.SaveBroadcast()
2198 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"AddChannelDevice\" successfully added device \"%s\""), *OutputDevice->GetFName().ToString())
```

<a id="sym-837374"></a>

## FAvaRundownServer::HandleEditChannelDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2201 · function

```
void FAvaRundownServer::HandleEditChannelDevice(const FAvaRundownEditChannelDevice & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2201–2241

```
2204 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2205 Если (InMessage.ChannelName.IsEmpty() || InMessage.MediaOutputName.IsEmpty())
2207   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"EditChannelDevice\" Failed. Reason: One or more Empty Parameters."))
2208   Завершает вызов без значения
2211 Объявляет — const FName ChannelName(InMessage.ChannelName);
2212 Объявляет — const FAvaBroadcastOutputChannel& OutputChannel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
2213 Если (!OutputChannel.IsValidChannel())
2215   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"EditChannelDevice\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
2216   Завершает вызов без значения
2219 Если (OutputChannel.GetState() == EAvaBroadcastChannelState::Live)
2221   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"EditChannelDevice\" Failed. Reason: Channel is Live."), *InMessage.ChannelName)
2222   Завершает вызов без значения
2225 Объявляет — UMediaOutput* MediaOutput = UE::AvaRundownServer::Private::FindChannelMediaOutput(OutputChannel, InMessage.MediaOutputName);
2227 Если (!MediaOutput)
2229   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"EditChannelDevice\" Failed. Reason: Invalid Device \"%s\"."), *InMessage.MediaOutputName)
2230   Завершает вызов без значения
2233 Вызывает FAvaRundownServerMediaOutputUtils::EditMediaOutput(MediaOutput, InMessage.Data)
2235 Если (InMessage.bSaveBroadcast)
2237   Вызывает Broadcast.SaveBroadcast()
2240 Вызывает SendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"EditChannelDevice\". Successfully edited device \"%s\" on \"%s\""), *InMessage.MediaOutputName, *InMessage.ChannelName)
```

<a id="sym-837375"></a>

## FAvaRundownServer::HandleRemoveChannelDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2243 · function

```
void FAvaRundownServer::HandleRemoveChannelDevice(const FAvaRundownRemoveChannelDevice & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2243–2296

```
2246 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2247 Если (InMessage.ChannelName.IsEmpty() || InMessage.MediaOutputName.IsEmpty())
2249   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RemoveChannelDevice\" Failed. Reason: One or more Empty Parameters."))
2250   Завершает вызов без значения
2252 Объявляет — const FName ChannelName(InMessage.ChannelName);
2253 Объявляет — const FAvaBroadcastOutputChannel& OutputChannel = Broadcast.GetCurrentProfile().GetChannel(ChannelName);
2254 Если (!OutputChannel.IsValidChannel())
2256   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RemoveChannelDevice\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
2257   Завершает вызов без значения
2260 Если (OutputChannel.GetState() == EAvaBroadcastChannelState::Live)
2262   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RemoveChannelDevice\" Failed. Reason: Channel is Live."), *InMessage.ChannelName)
2263   Завершает вызов без значения
2266 Объявляет — UMediaOutput* MediaOutput = UE::AvaRundownServer::Private::FindChannelMediaOutput(OutputChannel, InMessage.MediaOutputName);
2268 Если (!MediaOutput)
2270   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RemoveChannelDevice\" Failed. Reason: Invalid Device \"%s\"."), *InMessage.MediaOutputName)
2271   Завершает вызов без значения
2274 Ветка препроцессора — #if WITH_EDITOR
2275   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveMediaOutput", "Remove Media Output"));
2276   Вызывает Broadcast.Modify()
2279 Объявляет — const int32 RemovedCount = Broadcast.GetCurrentProfile().RemoveChannelMediaOutputs(ChannelName, TArray{MediaOutput});
2281 Если (RemovedCount == 0)
2283   Ветка препроцессора — #if WITH_EDITOR
2284     Вызывает Transaction.Cancel()
2286   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"RemoveChannelDevice\" Didn't remove device."))
2287   Завершает вызов без значения
2290 Если (InMessage.bSaveBroadcast)
2292   Вызывает Broadcast.SaveBroadcast()
2295 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"RemoveChannelDevice\" Removed Device \"%s\""), *InMessage.MediaOutputName)
```

<a id="sym-837376"></a>

## FAvaRundownServer::HandleGetChannelQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2298 · function

```
void FAvaRundownServer::HandleGetChannelQualitySettings(const FAvaRundownGetChannelQualitySettings & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2298–2313

```
2300 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2301 Объявляет — const FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannel(FName(InMessage.ChannelName));
2302 Если (!Channel.IsValidChannel())
2304   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"GetChannelQualitySettings\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
2305   Завершает вызов без значения
2308 Объявляет — FAvaRundownChannelQualitySettings* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownChannelQualitySettings>();
2309 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
2310 Записывает в ReplyMessage->ChannelName значение InMessage.ChannelName
2311 Записывает в ReplyMessage->Features значение Channel.GetViewportQualitySettings().Features
2312 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837377"></a>

## FAvaRundownServer::HandleSetChannelQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2315 · function

```
void FAvaRundownServer::HandleSetChannelQualitySettings(const FAvaRundownSetChannelQualitySettings & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2315–2327

```
2317 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2318 Объявляет — FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannelMutable(FName(InMessage.ChannelName));
2319 Если (!Channel.IsValidChannel())
2321   Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Error, TEXT("\"SetChannelQualitySettings\" Failed. Reason: Invalid Channel \"%s\"."), *InMessage.ChannelName)
2322   Завершает вызов без значения
2325 Вызывает Channel.SetViewportQualitySettings(FAvaViewportQualitySettings(InMessage.Features))
2326 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"SetChannelQualitySettings\" Channel \"%s\" success."), *InMessage.ChannelName)
```

<a id="sym-837378"></a>

## FAvaRundownServer::HandleSaveBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2329 · function

```
void FAvaRundownServer::HandleSaveBroadcast(const FAvaRundownSaveBroadcast & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2329–2334

```
2331 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
2332 Вызывает Broadcast.SaveBroadcast()
2333 Вызывает LogAndSendMessage(InContext->GetSender(), InMessage.RequestId, ELogVerbosity::Log, TEXT("\"SaveBroadcast\" success."))
```

<a id="sym-837379"></a>

## FAvaRundownServer::HandleGetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2336 · function

```
void FAvaRundownServer::HandleGetDevices(const FAvaRundownGetDevices & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 2336–2393

```
2339 Объявляет — FAvaRundownDevicesList* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownDevicesList>();
2340 Записывает в ReplyMessage->RequestId значение InMessage.RequestId
2341 Объявляет — const FAvaOutputTreeItemPtr OutputDevices = MakeShared<FAvaBroadcastOutputRootItem>();
2342 Объявляет — IAvaBroadcastOutputTreeItem::FRefreshChildrenParams RefreshDevicesParams;
2343 Записывает в RefreshDevicesParams.bShowAllMediaOutputClasses значение InMessage.bShowAllMediaOutputClasses
2344 Вызывает FAvaBroadcastOutputTreeItem::RefreshTree(OutputDevices, RefreshDevicesParams)
2347 Перебор — for (const TSharedPtr<IAvaBroadcastOutputTreeItem>& ServerItem : OutputDevices->GetChildren())
2349   Объявляет — const FAvaBroadcastOutputServerItem* OutputServerItem = ServerItem->CastTo<FAvaBroadcastOutputServerItem>();
2350   Если (!OutputServerItem)
2352     Переходит к следующей итерации — continue;
2355   Перебор — for (const TSharedPtr<IAvaBroadcastOutputTreeItem>& ClassItem : ServerItem->GetChildren())
2357     Объявляет — const FAvaBroadcastOutputClassItem* AvaOutputClassItem = ClassItem->CastTo<FAvaBroadcastOutputClassItem>();
2358     Если (!AvaOutputClassItem)
2360       Переходит к следующей итерации — continue;
2363     Объявляет — FAvaRundownOutputClassItem OutputClassItem;
2364     Записывает в OutputClassItem.Name значение ClassItem->GetDisplayName().ToString()
2365     Записывает в OutputClassItem.Server значение OutputServerItem->GetServerName()
2367     Перебор — for (const TSharedPtr<IAvaBroadcastOutputTreeItem>& OutputDeviceItem : AvaOutputClassItem->GetChildren())
2369       Если (!OutputDeviceItem->IsA<FAvaBroadcastOutputDeviceItem>())
2371         Переходит к следующей итерации — continue;
2374       Объявляет — FAvaRundownOutputDeviceItem DeviceItem;
2375       Записывает в DeviceItem.Name значение OutputDeviceItem->GetDisplayName().ToString()
2379       Вызывает OutputClassItem.Devices.Push(MoveTemp(DeviceItem))
2382     Если (OutputClassItem.Devices.IsEmpty())
2384       Объявляет — FAvaRundownOutputDeviceItem DeviceItem;
2385       Записывает в DeviceItem.Name значение OutputClassItem.Name
2386       Вызывает OutputClassItem.Devices.Push(MoveTemp(DeviceItem))
2389     Вызывает ReplyMessage->DeviceClasses.Push(MoveTemp(OutputClassItem))
2392 Вызывает SendResponse(ReplyMessage, InContext->GetSender())
```

<a id="sym-837380"></a>

## FAvaRundownServer::LogAndSendMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2395 · function

```
void FAvaRundownServer::LogAndSendMessage(const FMessageAddress & InSender,int32 InRequestId,ELogVerbosity::Type InVerbosity,const TCHAR * InFormat,...) const
```

AST · строки 2395–2426

```
2397 Объявляет — TCHAR TempString[1024];
2398 Объявляет — va_list Args;
2399 Вызывает va_start(Args, InFormat)
2400 Вызывает FCString::GetVarArgs(TempString, UE_ARRAY_COUNT(TempString), InFormat, Args)
2401 Вызывает va_end(Args)
2405 Выбор ветви — switch (InVerbosity)
2407   Ветка ELogVerbosity::Type::Log
2408     Вызывает UE_LOGF(LogAvaRundownServer, Log, "%ls", TempString)
2409     Выходит из ближайшего цикла или switch — break;
2410   Ветка ELogVerbosity::Type::Display
2411     Вызывает UE_LOGF(LogAvaRundownServer, Display, "%ls", TempString)
2412     Выходит из ближайшего цикла или switch — break;
2413   Ветка ELogVerbosity::Type::Warning
2414     Вызывает UE_LOGF(LogAvaRundownServer, Warning, "%ls", TempString)
2415     Выходит из ближайшего цикла или switch — break;
2416   Ветка ELogVerbosity::Type::Error
2417     Вызывает UE_LOGF(LogAvaRundownServer, Error, "%ls", TempString)
2418     Выходит из ближайшего цикла или switch — break;
2419   Ветка default
2420     Вызывает UE_LOGF(LogAvaRundownServer, Log, "%ls", TempString)
2421     Выходит из ближайшего цикла или switch — break;
2425 Вызывает SendMessageImpl(InSender, InRequestId, InVerbosity, TempString)
```

<a id="sym-837381"></a>

## FAvaRundownServer::SendMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2428 · function

```
void FAvaRundownServer::SendMessage(const FMessageAddress & InSender,int32 InRequestId,ELogVerbosity::Type InVerbosity,const TCHAR * InFormat,...) const
```

AST · строки 2428–2438

```
2430 Объявляет — TCHAR TempString[1024];
2431 Объявляет — va_list Args;
2432 Вызывает va_start(Args, InFormat)
2433 Вызывает FCString::GetVarArgs(TempString, UE_ARRAY_COUNT(TempString), InFormat, Args)
2434 Вызывает va_end(Args)
2437 Вызывает SendMessageImpl(InSender, InRequestId, InVerbosity, TempString)
```

<a id="sym-837382"></a>

## FAvaRundownServer::SendMessageImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2440 · function

```
void FAvaRundownServer::SendMessageImpl(const FMessageAddress & InSender,int32 InRequestId,ELogVerbosity::Type InVerbosity,const TCHAR * InMsg) const
```

AST · строки 2440–2447

```
2442 Объявляет — FAvaRundownServerMsg* ErrorMessage = FMessageEndpoint::MakeMessage<FAvaRundownServerMsg>();
2443 Записывает в ErrorMessage->RequestId значение InRequestId
2444 Записывает в ErrorMessage->Verbosity значение ToString(InVerbosity)
2445 Записывает в ErrorMessage->Text значение InMsg
2446 Вызывает SendResponse(ErrorMessage, InSender)
```

<a id="sym-837383"></a>

## FAvaRundownServer::RegisterConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2449 · function

```
void FAvaRundownServer::RegisterConsoleCommands()
```

AST · строки 2449–2462

```
2451 Если (ConsoleCommands.Num() != 0)
2453   Завершает вызов без значения
2456 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundownServer.Status"), TEXT("Display current status of all server info."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAvaRundownServer::ShowStatusCommand), ECVF_Default ))
```

<a id="sym-837384"></a>

## FAvaRundownServer::ShowStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2464 · function

```
void FAvaRundownServer::ShowStatusCommand(const TArray<FString> & InArgs)
```

AST · строки 2464–2495

```
2466 Вызывает UE_LOGF(LogAvaRundownServer, Display, "Rundown Server: \"%ls\"", *HostName)
2467 Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Endpoint Bus Address: \"%ls\"", MessageEndpoint.IsValid() ? *MessageEndpoint->GetAddress().ToString() : TEXT("Invalid"))
2468 Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Computer: \"%ls\"", *HostName)
2470 Перебор — for (const TPair<FMessageAddress, TSharedPtr<FClientInfo>>& Client : Clients)
2472   Объявляет — const FClientInfo& ClientInfo = *Client.Value;
2473   Вызывает UE_LOGF(LogAvaRundownServer, Display, "Connected Client: \"%ls\"", *ClientInfo.Address.ToString())
2474   Вызывает UE_LOGF(LogAvaRundownServer, Display, "   - Api Version: %d", ClientInfo.ApiVersion)
2477 Вызывает UE_LOGF(LogAvaRundownServer, Display, "Rundown Caches:")
2478 Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Editing Rundown: \"%ls\"", *EditCommandContext.GetCurrentRundownPath().ToString())
2479 Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Editing PageId: \"%d\"", EditCommandContext.ManagedPageId)
2480 Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Playing Rundown: \"%ls\"", *PlaybackCommandContext.GetCurrentRundownPath().ToString())
2482 Если (const UAvaRundown* CurrentPlaybackRundown = PlaybackCommandContext.GetCurrentRundown())
2484   Объявляет — TArray<int32> PlayingPages = CurrentPlaybackRundown->GetPlayingPageIds();
2485   Перебор — for (const int32 PlayingPageId : PlayingPages)
2487     Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Playing PageId: \"%d\"", PlayingPageId)
2489   Объявляет — TArray<int32> PreviewingPages = CurrentPlaybackRundown->GetPreviewingPageIds();
2490   Перебор — for (const int32 PreviewingPageId : PreviewingPages)
2492     Вызывает UE_LOGF(LogAvaRundownServer, Display, "- Previewing PageId: \"%d\"", PreviewingPageId)
```

<a id="sym-837385"></a>

## FAvaRundownServer::NotifyPlaybackContextSwitch

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2497 · function

```
void FAvaRundownServer::NotifyPlaybackContextSwitch(const FSoftObjectPath & InPreviousRundownPath,const FSoftObjectPath & InNewRundownPath) const
```

AST · строки 2497–2508

```
2499 Если (ClientAddresses.IsEmpty())
2501   Завершает вызов без значения
2504 Объявляет — FAvaRundownPlaybackContextChanged* Notification = FMessageEndpoint::MakeMessage<FAvaRundownPlaybackContextChanged>();
2505 Записывает в Notification->PreviousRundown значение InPreviousRundownPath.ToString()
2506 Записывает в Notification->NewRundown значение InNewRundownPath.ToString()
2507 Вызывает SendResponse(Notification, ClientAddresses)
```

<a id="sym-837386"></a>

## FAvaRundownServer::NotifyAssetEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2510 · function

```
void FAvaRundownServer::NotifyAssetEvent(const FAssetData & InAssetData,const EAvaRundownAssetEvent InEventType) const
```

AST · строки 2510–2526

```
2512 Если (ClientAddresses.IsEmpty())
2514   Завершает вызов без значения
2518 Объявляет — FAvaRundownAssetsChanged* Message = FMessageEndpoint::MakeMessage<FAvaRundownAssetsChanged>();
2519 Записывает в Message->AssetName значение InAssetData.AssetName.ToString()
2520 Записывает в Message->AssetPath значение InAssetData.GetSoftObjectPath().ToString()
2521 Записывает в Message->AssetClass значение InAssetData.AssetClassPath.ToString()
2522 Записывает в Message->bIsPlayable значение FAvaPlaybackUtils::IsPlayableAsset(InAssetData)
2523 Записывает в Message->EventType значение InEventType
2525 Вызывает SendResponse(Message, ClientAddresses)
```

<a id="sym-837387"></a>

## FAvaRundownServer::FinishGetChannelImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2528 · function

```
void FAvaRundownServer::FinishGetChannelImage(const FRequestInfo & InRequestInfo,const TSharedPtr<FChannelImage> & InChannelImage)
```

AST · строки 2528–2582

```
2530 Объявляет — FAvaRundownChannelImage* ReplyMessage = FMessageEndpoint::MakeMessage<FAvaRundownChannelImage>();
2531 Записывает в ReplyMessage->RequestId значение InRequestInfo.RequestId
2532 Объявляет — FImage Image;
2533 Объявляет — bool bSuccess = false;
2537 Объявляет — constexpr EPixelFormat Format = PF_B8G8R8A8;
2538 Объявляет — const int32 ImageBytes = CalculateImageBytes(InChannelImage->SizeX, InChannelImage->SizeY, 0, Format);
2539 Вызывает Image.RawData.AddUninitialized(ImageBytes)
2540 Вызывает FMemory::Memcpy( Image.RawData.GetData(), InChannelImage->RawPixels.GetData(), InChannelImage->RawPixels.Num() * sizeof(FColor) )
2541 Записывает в Image.SizeX значение InChannelImage->SizeX
2542 Записывает в Image.SizeY значение InChannelImage->SizeY
2543 Записывает в Image.NumSlices значение 1
2544 Записывает в Image.Format значение ERawImageFormat::BGRA8
2545 Записывает в Image.GammaSpace значение EGammaSpace::sRGB
2551 Объявляет — FImage ResizedImage;
2552 Вызывает Image.ResizeTo(ResizedImage, Image.GetWidth() * .25f, Image.GetHeight() * .25f, Image.Format, EGammaSpace::Linear)
2554 Объявляет — TArray64<uint8> CompressedData;
2555 Если (FImageUtils::CompressImage(CompressedData,TEXT("JPEG"), ResizedImage, 95))
2557   Объявляет — const uint32 SafeMessageSizeLimit = UE::AvaMediaMessageUtils::GetSafeMessageSizeLimit();
2558   Если (CompressedData.Num() > SafeMessageSizeLimit)
2560     Вызывает LogAndSendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Error, TEXT("\"GetChannelImage\" Failed. Reason: (DataSize: %d) is larger that the safe size limit for udp segmenter (%d)."), CompressedData.Num(), SafeMessageSizeLimit)
2563     Завершает вызов без значения
2566   Вызывает ReplyMessage->ImageData.Append(CompressedData.GetData(), CompressedData.GetAllocatedSize())
2567   Записывает в bSuccess значение true
2571 Если (!bSuccess)
2573   Вызывает LogAndSendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Error, TEXT("\"GetChannelImage\" Failed. Reason: Unable to retrieve Channel Image."))
2575   Завершает вызов без значения
2578 Вызывает SendResponse(ReplyMessage, InRequestInfo.Sender)
2581 Вызывает AvailableChannelImages.Add(InChannelImage)
```

<a id="sym-837388"></a>

## FAvaRundownServer::HandlePageActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2584 · function

```
void FAvaRundownServer::HandlePageActions(const FRequestInfo & InRequestInfo,const TArray<int32> & InPageIds,bool bInIsPreview,FName InPreviewChannelName,EAvaRundownPageActions InAction) const
```

AST · строки 2584–2738

```
2587 Объявляет — using namespace UE::AvaRundownServer::Private;
2589 Объявляет — UAvaRundown* Rundown = PlaybackCommandContext.GetCurrentRundown();
2591 Если (!Rundown)
2593   Вызывает LogAndSendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Error, TEXT("\"PageAction\" Failed. Reason: no rundown currently loaded for playback."))
2595   Завершает вызов без значения
2600 Объявляет — FString InvalidPages;
2601 Перебор — for (const int32 PageId : InPageIds)
2603   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
2604   Если (!Page.IsValidPage())
2606     Вызывает InvalidPages.Appendf(TEXT("%s%d"), InvalidPages.IsEmpty() ? TEXT("") : TEXT(", "), PageId)
2610 Если (!InvalidPages.IsEmpty())
2612   Вызывает LogAndSendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Error, TEXT("\"PageAction\" Failed. Reason: PageIds {%s} are invalid."), *InvalidPages)
2614   Завершает вызов без значения
2618 Объявляет — const FName PreviewChannelName = !InPreviewChannelName.IsNone() ? InPreviewChannelName : UAvaRundown::GetDefaultPreviewChannelName();
2620 Объявляет — const FName CommandChannelName = bInIsPreview ? InPreviewChannelName : NAME_None;
2622 Объявляет — bool bSuccess = false;
2623 Объявляет — FString FailureReason;
2624 Выбор ветви — switch (InAction)
2626   Ветка EAvaRundownPageActions::Load
2627     Перебор — for (const int32 PageId : InPageIds)
2629       Обновляет bSuccess операцией |= с Rundown->GetPageLoadingManager().RequestLoadPage(PageId, bInIsPreview, PreviewChannelName)
2631     Выходит из ближайшего цикла или switch — break;
2632   Ветка EAvaRundownPageActions::Unload
2633     Перебор — for (const int32 PageId : InPageIds)
2635       Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
2636       Если (Page.IsValidPage())
2638         Обновляет bSuccess операцией |= с Rundown->UnloadPage(PageId, (bInIsPreview ? PreviewChannelName : Page.GetChannelName()).ToString())
2641     Выходит из ближайшего цикла или switch — break;
2642   Ветка EAvaRundownPageActions::Play
2643     Записывает в bSuccess значение !Rundown->PlayPages(InPageIds, bInIsPreview ? EAvaRundownPagePlayType::PreviewFromStart : EAvaRundownPagePlayType::PlayFromStart, PreviewChannelName, EAvaRundownPagePlaySource::Server).IsEmpty()
2644     Выходит из ближайшего цикла или switch — break;
2645   Ветка EAvaRundownPageActions::PlayNext
2647     Объявляет — const int32 NextPageId = FAvaRundownPlaybackUtils::GetPageIdToPlayNext(Rundown, UAvaRundown::InstancePageList, bInIsPreview, PreviewChannelName);
2648     Если (FAvaRundownPlaybackUtils::IsPageIdValid(NextPageId))
2650       Записывает в bSuccess значение Rundown->PlayPage(NextPageId, bInIsPreview ? EAvaRundownPagePlayType::PreviewFromFrame : EAvaRundownPagePlayType::PlayFromStart, PreviewChannelName, EAvaRundownPagePlaySource::Server)
2652     Выходит из ближайшего цикла или switch — break;
2654   Ветка EAvaRundownPageActions::Stop
2655     Если (InPageIds.IsEmpty())
2658       Объявляет — const TArray<int32> PageIds = GetPlayingPages(Rundown, bInIsPreview, CommandChannelName);
2659       Записывает в bSuccess значение !Rundown->StopPages(PageIds, EAvaRundownPageStopOptions::Default, bInIsPreview, PreviewChannelName).IsEmpty()
2661     Иначе
2663       Записывает в bSuccess значение !Rundown->StopPages(InPageIds, EAvaRundownPageStopOptions::Default, bInIsPreview, PreviewChannelName).IsEmpty()
2665     Выходит из ближайшего цикла или switch — break;
2666   Ветка EAvaRundownPageActions::ForceStop
2667     Если (InPageIds.IsEmpty())
2670       Объявляет — const TArray<int32> PageIds = GetPlayingPages(Rundown, bInIsPreview, CommandChannelName);
2671       Записывает в bSuccess значение !Rundown->StopPages(PageIds, EAvaRundownPageStopOptions::ForceNoTransition, bInIsPreview, PreviewChannelName).IsEmpty()
2673     Иначе
2675       Записывает в bSuccess значение !Rundown->StopPages(InPageIds, EAvaRundownPageStopOptions::ForceNoTransition, bInIsPreview, PreviewChannelName).IsEmpty()
2677     Выходит из ближайшего цикла или switch — break;
2678   Ветка EAvaRundownPageActions::Continue
2679     Если (InPageIds.IsEmpty())
2682       Объявляет — const TArray<int32> PageIds = GetPlayingPages(Rundown, bInIsPreview, CommandChannelName);
2683       Записывает в bSuccess значение ContinuePages(Rundown, PageIds, bInIsPreview, PreviewChannelName, FailureReason)
2685     Иначе
2687       Записывает в bSuccess значение ContinuePages(Rundown, InPageIds, bInIsPreview, PreviewChannelName, FailureReason)
2689     Выходит из ближайшего цикла или switch — break;
2690   Ветка EAvaRundownPageActions::UpdateValues
2691     Если (InPageIds.IsEmpty())
2694       Объявляет — const TArray<int32> PageIds = GetPlayingPages(Rundown, bInIsPreview, CommandChannelName);
2695       Записывает в bSuccess значение UpdatePagesValues(Rundown, PageIds, bInIsPreview, PreviewChannelName)
2697     Иначе
2699       Записывает в bSuccess значение UpdatePagesValues(Rundown, InPageIds, bInIsPreview, PreviewChannelName)
2701     Выходит из ближайшего цикла или switch — break;
2702   Ветка EAvaRundownPageActions::TakeToProgram
2704     Объявляет — const TArray<int32> PageIds = FAvaRundownPlaybackUtils::GetPagesToTakeToProgram(Rundown, InPageIds, PreviewChannelName);
2705     Вызывает Rundown->PlayPages(PageIds, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Server)
2707     Выходит из ближайшего цикла или switch — break;
2708   Ветка default
2709     Вызывает FailureReason.Appendf(TEXT("Invalid action. "))
2710     Выходит из ближайшего цикла или switch — break;
2713 Объявляет — const TCHAR* CommandName = bInIsPreview ? TEXT("PagePreviewAction") : TEXT("PageAction");
2723 Если (bSuccess)
2725   Вызывает SendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Log, TEXT("\"%s\" Ok."), CommandName)
2728 Иначе
2728   Если (!FailureReason.IsEmpty())
2730     Вызывает LogAndSendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Error, TEXT("\"%s\" Failed. Reason: %s"), CommandName, *FailureReason)
2733   Иначе
2735     Вызывает LogAndSendMessage(InRequestInfo.Sender, InRequestInfo.RequestId, ELogVerbosity::Error, TEXT("\"%s\" Failed."), CommandName)
```

<a id="sym-837389"></a>

## FAvaRundownServer::GetOrLoadRundownForEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2740 · function

```
UAvaRundown * FAvaRundownServer::GetOrLoadRundownForEdit(const FMessageAddress & InSender,int32 InRequestId,const FString & InRundownPath)
```

AST · строки 2740–2775

```
2742 Объявляет — UAvaRundown* Rundown;
2744 Если (!InRundownPath.IsEmpty())
2749   Объявляет — const FSoftObjectPath NewRundownPath(InRundownPath);
2751   Записывает в Rundown значение GetOrLoadRundownForContext(NewRundownPath, EditCommandContext)
2753   Если (!Rundown)
2755     Вызывает LogAndSendMessage(InSender, InRequestId, ELogVerbosity::Error, TEXT("Failed to load Rundown \"%s\"."), *InRundownPath)
2758 Иначе
2761   Записывает в Rundown значение EditCommandContext.GetCurrentRundown()
2764   Если (!Rundown)
2766     Записывает в Rundown значение GetOrLoadRundownForContext(PlaybackCommandContext.GetCurrentRundownPath(), EditCommandContext)
2769   Если (!Rundown)
2771     Вызывает LogAndSendMessage(InSender, InRequestId, ELogVerbosity::Error, TEXT("No rundown path specified and no rundown currently loaded."))
2774 Возвращает Rundown
```

<a id="sym-837390"></a>

## FAvaRundownServer::OnMessageBusNotification

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2777 · function

```
void FAvaRundownServer::OnMessageBusNotification(const FMessageBusNotification & InNotification)
```

AST · строки 2777–2805

```
2780 Если (InNotification.NotificationType == EMessageBusNotification::Unregistered)
2782   Объявляет — TWeakPtr<FAvaRundownServer> ServerWeak = SharedThis(this);
2783   Объявляет — auto RemoveClient = [ServerWeak, RegistrationAddress = InNotification.RegistrationAddress]() { if (const TSharedPtr<FAvaRundownServer> Server = ServerWeak.Pin()) { if (Server->Clients.Contains(RegistrationAddress)) { UE_LOGF(LogAvaRundownServer, Log, "Client \"%ls\" disconnected.", *RegistrationAddress.ToString()); Server->Clients.Remove(RegistrationAddress); Server->RefreshClientAddresses(); } } };
2796   Если (IsInGameThread())
2798     Вызывает RemoveClient()
2800   Иначе
2802     Вызывает Async(EAsyncExecution::TaskGraphMainThread, MoveTemp(RemoveClient))
```

<a id="sym-837391"></a>

## FAvaRundownServer::OnMessageBusNotification::__anon0ace472a0802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2784 · function

```
FAvaRundownServer::OnMessageBusNotification::__anon0ace472a0802()
```

Лямбда AST · строки 2784–2794

```
2783 Захват лямбды — [ServerWeak, RegistrationAddress = InNotification.RegistrationAddress]
2785 Если (const TSharedPtr<FAvaRundownServer> Server = ServerWeak.Pin())
2787   Если (Server->Clients.Contains(RegistrationAddress))
2789     Вызывает UE_LOGF(LogAvaRundownServer, Log, "Client \"%ls\" disconnected.", *RegistrationAddress.ToString())
2790     Вызывает Server->Clients.Remove(RegistrationAddress)
2791     Вызывает Server->RefreshClientAddresses()
```

<a id="sym-837392"></a>

## FAvaRundownServer::RefreshClientAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2807 · function

```
void FAvaRundownServer::RefreshClientAddresses()
```

AST · строки 2807–2814

```
2809 Вызывает ClientAddresses.Reset(Clients.Num())
2810 Перебор — for (const TPair<FMessageAddress, TSharedPtr<FClientInfo>>& Client : Clients)
2812   Вызывает ClientAddresses.Add(Client.Key)
```

<a id="sym-837393"></a>

## FAvaRundownServer::FRundownEntry::FRundownEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2816 · function

```
FAvaRundownServer::FRundownEntry::FRundownEntry(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath)
```

Границы Ctags · строки 2816–2830

```
2819 Объявляет — const TStrongObjectPtr<UAvaRundown> LoadedRundown = UE::AvaRundownServer::Private::LoadRundown(InRundownPath);
2820 Записывает в Rundown значение LoadedRundown.IsValid() ? LoadedRundown.Get() : nullptr
2822 Если (Rundown && InRundownServer)
2824   Объявляет — const TSharedRef<FAvaRundownServer> RundownServerRef = InRundownServer.ToSharedRef();
2825   Вызывает Rundown->GetOnPagesChanged().AddSP(RundownServerRef, &FAvaRundownServer::OnPagesChanged)
2826   Вызывает Rundown->GetOnPageListChanged().AddSP(RundownServerRef, &FAvaRundownServer::OnPageListChanged)
2827   Вызывает Rundown->GetOnCanClosePlaybackContext().AddSP(RundownServerRef, &FAvaRundownServer::OnCanClosePlaybackContext)
2828   Вызывает Rundown->GetOnPageTransitionRemoving().AddSP(RundownServerRef, &FAvaRundownServer::OnPageTransitionRemoved)
```

<a id="sym-837394"></a>

## FAvaRundownServer::FRundownEntry::~FRundownEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2832 · function

```
FAvaRundownServer::FRundownEntry::~FRundownEntry()
```

Границы Ctags · строки 2832–2841

```
2834 Если (Rundown)
2836   Вызывает Rundown->GetOnPagesChanged().RemoveAll(RundownServerRaw)
2837   Вызывает Rundown->GetOnPageListChanged().RemoveAll(RundownServerRaw)
2838   Вызывает Rundown->GetOnCanClosePlaybackContext().RemoveAll(RundownServerRaw)
2839   Вызывает Rundown->GetOnPageTransitionRemoving().RemoveAll(RundownServerRaw)
```

<a id="sym-837395"></a>

## FAvaRundownServer::CompactLoadedRundownCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2843 · function

```
void FAvaRundownServer::CompactLoadedRundownCache()
```

AST · строки 2843–2853

```
2845 Цикл — for (TMap<FSoftObjectPath, TWeakPtr<FRundownEntry>>::TIterator ContextIterator = LoadedRundownCache.CreateIterator(); ContextIterator; ++ContextIterator )
2848   Если (!ContextIterator->Value.IsValid())
2850     Вызывает ContextIterator.RemoveCurrent()
```

<a id="sym-837396"></a>

## FAvaRundownServer::GetOrLoadRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2855 · function

```
TSharedPtr<FAvaRundownServer::FRundownEntry> FAvaRundownServer::GetOrLoadRundown(const FSoftObjectPath & InRundownPath)
```

AST · строки 2855–2875

```
2857 Если (const TWeakPtr<FRundownEntry>* ExistingEntryWeak = LoadedRundownCache.Find(InRundownPath))
2859   Если (TSharedPtr<FRundownEntry> ExistingEntry = (*ExistingEntryWeak).Pin())
2861     Возвращает ExistingEntry
2865 Объявляет — TSharedPtr<FRundownEntry> NewEntry = MakeShared<FRundownEntry>(SharedThis(this), InRundownPath);
2866 Если (NewEntry->IsValid())
2868   Вызывает CompactLoadedRundownCache()
2869   Вызывает LoadedRundownCache.Add(InRundownPath, NewEntry)
2870   Возвращает NewEntry
2874 Возвращает nullptr
```

<a id="sym-837397"></a>

## FAvaRundownServer::GetOrLoadRundownForContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2877 · function

```
UAvaRundown * FAvaRundownServer::GetOrLoadRundownForContext(const FSoftObjectPath & InRundownPath,FCommandContext & InContext)
```

AST · строки 2877–2893

```
2879 Если (InRundownPath != InContext.GetCurrentRundownPath())
2881   Если (const TSharedPtr<FRundownEntry> NewRundownEntry = GetOrLoadRundown(InRundownPath))
2883     Вызывает InContext.SetCurrentRundown(SharedThis(this), InRundownPath, NewRundownEntry)
2885   Иначе
2889     Возвращает nullptr
2892 Возвращает InContext.GetCurrentRundown()
```

<a id="sym-837398"></a>

## FAvaRundownServer::FindPagePlayerForInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2895 · function

```
UAvaRundownPagePlayer * FAvaRundownServer::FindPagePlayerForInstance(const FAvaPlaybackInstance & InPlaybackInstance) const
```

AST · строки 2895–2938

```
2898 Объявляет — const int32 PageId = UAvaRundownPagePlayer::GetPageIdFromInstanceUserData(InPlaybackInstance.GetInstanceUserData());
2901 Перебор — for (const TPair<FSoftObjectPath, TWeakPtr<FRundownEntry>>& RundownEntryWeak : LoadedRundownCache)
2903   Объявляет — const TSharedPtr<FRundownEntry> RundownEntry = RundownEntryWeak.Value.Pin();
2904   Если (!RundownEntry)
2906     Переходит к следующей итерации — continue;
2909   Объявляет — const UAvaRundown* Rundown = RundownEntry->GetRundown();
2910   Если (!Rundown)
2912     Переходит к следующей итерации — continue;
2916   Если (PageId != FAvaRundownPage::InvalidPageId && !Rundown->GetPage(PageId).IsValidPage())
2918     Переходит к следующей итерации — continue;
2922   Перебор — for (const TObjectPtr<UAvaRundownPagePlayer>& PagePlayer : Rundown->GetPagePlayers())
2925     Если (PageId != FAvaRundownPage::InvalidPageId && PagePlayer->PageId != PageId)
2927       Переходит к следующей итерации — continue;
2931     Если (PagePlayer->FindInstancePlayerByInstanceId(InPlaybackInstance.GetInstanceId()))
2933       Возвращает PagePlayer.Get()
2937 Возвращает nullptr
```

<a id="sym-837399"></a>

## FAvaRundownServer::OnPlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2940 · function

```
void FAvaRundownServer::OnPlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

AST · строки 2940–2958

```
2942 Объявляет — const UAvaRundownPagePlayer* PagePlayer = FindPagePlayerForInstance(InPlaybackInstance);
2943 Если (!PagePlayer)
2945   Завершает вызов без значения
2947 Объявляет — UAvaRundown* Rundown = PagePlayer->GetRundown();
2948 Если (!Rundown)
2950   Завершает вызов без значения
2953 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PagePlayer->PageId);
2954 Если (Page.IsValidPage())
2956   Вызывает PageStatusChanged(Rundown, Page)
```

<a id="sym-837400"></a>

## FAvaRundownServer::OnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2960 · function

```
void FAvaRundownServer::OnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InSequenceEvent)
```

AST · строки 2960–2990

```
2962 Если (!InPlayable || !InPlayable->GetPlayableGroup())
2964   Завершает вызов без значения
2967 Объявляет — const UAvaRundown* CurrentPlaybackRundown = PlaybackCommandContext.GetCurrentRundown();
2968 Если (!CurrentPlaybackRundown)
2970   Завершает вызов без значения
2973 Объявляет — const FName ChannelName = InPlayable->GetPlayableGroup()->GetChannelName();
2974 Объявляет — const int32 PageId = UAvaRundownPagePlayer::GetPageIdFromInstanceUserData(InPlayable->GetUserData());
2976 Если (!CurrentPlaybackRundown->FindPagePlayer(PageId, ChannelName))
2978   Завершает вызов без значения
2981 Объявляет — FAvaRundownPageSequenceEvent* Message = FMessageEndpoint::MakeMessage<FAvaRundownPageSequenceEvent>();
2982 Записывает в Message->Channel значение ChannelName.ToString()
2983 Записывает в Message->PageId значение PageId
2984 Записывает в Message->InstanceId значение InPlayable->GetInstanceId()
2985 Записывает в Message->AssetPath значение InPlayable->GetSourceAssetPath().ToString()
2986 Записывает в Message->SequenceLabel значение InSequenceLabel.ToString()
2987 Записывает в Message->Event значение InSequenceEvent
2989 Вызывает SendResponse(Message, ClientAddresses)
```

<a id="sym-837401"></a>

## FAvaRundownServer::OnPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 2992 · function

```
void FAvaRundownServer::OnPlayableTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InPlayableTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

AST · строки 2992–3026

```
2994 Объявляет — const UAvaRundown* CurrentPlaybackRundown = PlaybackCommandContext.GetCurrentRundown();
2995 Если (!CurrentPlaybackRundown)
2997   Завершает вызов без значения
3000 Если (!EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::Finished | EAvaPlayableTransitionEventFlags::Starting))
3002   Завершает вызов без значения
3006 Объявляет — const UAvaRundownPageTransition* PageTransition = CurrentPlaybackRundown->GetPageTransition(InPlayableTransition->GetTransitionId());
3007 Если (!PageTransition)
3009   Завершает вызов без значения
3012 Объявляет — FAvaRundownPageTransitionEvent* Message = FMessageEndpoint::MakeMessage<FAvaRundownPageTransitionEvent>();
3014 Вызывает UE::AvaRundownServer::Private::FillPageTransitionInfo(*PageTransition, *Message)
3016 Если (EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::Finished))
3018   Записывает в Message->Event значение EAvaRundownPageTransitionEvents::Finished
3020 Иначе
3020   Если (EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::Starting))
3022     Записывает в Message->Event значение EAvaRundownPageTransitionEvents::Started
3025 Вызывает SendResponse(Message, ClientAddresses)
```

<a id="sym-837402"></a>

## FAvaRundownServer::OnPageTransitionRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3028 · function

```
void FAvaRundownServer::OnPageTransitionRemoved(UAvaRundown * InRundown,UAvaRundownPageTransition * InPageTransition)
```

AST · строки 3028–3043

```
3030 Объявляет — const UAvaRundown* CurrentPlaybackRundown = PlaybackCommandContext.GetCurrentRundown();
3032 Если (!CurrentPlaybackRundown || InRundown != CurrentPlaybackRundown || !InPageTransition)
3034   Завершает вызов без значения
3039 Объявляет — FAvaRundownPageTransitionEvent* Message = FMessageEndpoint::MakeMessage<FAvaRundownPageTransitionEvent>();
3040 Вызывает UE::AvaRundownServer::Private::FillPageTransitionInfo(*InPageTransition, *Message)
3041 Записывает в Message->Event значение EAvaRundownPageTransitionEvents::Finished
3042 Вызывает SendResponse(Message, ClientAddresses)
```

<a id="sym-837403"></a>

## FAvaRundownServer::OnCanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3045 · function

```
void FAvaRundownServer::OnCanClosePlaybackContext(const UAvaRundown * InRundown,bool & bOutResult) const
```

AST · строки 3045–3052

```
3047 Объявляет — const UAvaRundown* CurrentPlaybackRundown = PlaybackCommandContext.GetCurrentRundown();
3048 Если (CurrentPlaybackRundown != nullptr && CurrentPlaybackRundown == InRundown)
3050   Записывает в bOutResult значение false
```

<a id="sym-837404"></a>

## FAvaRundownServer::FEditCommandContext::~FEditCommandContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3054 · function

```
FAvaRundownServer::FEditCommandContext::~FEditCommandContext()
```

Передаёт управление SaveCurrentRemoteControlPresetToPage с аргументами true. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 3054–3057

```
3056 Вызывает SaveCurrentRemoteControlPresetToPage(true)
```

<a id="sym-837405"></a>

## FAvaRundownServer::FEditCommandContext::SetCurrentRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3059 · function

```
void FAvaRundownServer::FEditCommandContext::SetCurrentRundown(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath,const TSharedPtr<FRundownEntry> & InRundownEntry)
```

Границы Ctags · строки 3059–3063

```
3061 Вызывает SaveCurrentRemoteControlPresetToPage(true)
3062 Вызывает FCommandContext::SetCurrentRundown(InRundownServer, InRundownPath, InRundownEntry)
```

<a id="sym-837406"></a>

## FAvaRundownServer::FEditCommandContext::SaveCurrentRemoteControlPresetToPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3065 · function

```
void FAvaRundownServer::FEditCommandContext::SaveCurrentRemoteControlPresetToPage(bool bInUnregister)
```

Границы Ctags · строки 3065–3137

```
3067 Если (ManagedHandles.IsEmpty())
3069   Завершает вызов без значения
3072 Если (bInUnregister)
3074   Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedHandles.Instances)
3076     Вызывает FAvaRemoteControlUtils::UnregisterRemoteControlPreset(ManagedInstance->GetRemoteControlPreset())
3080 Объявляет — UAvaRundown* CurrentRundown = GetCurrentRundown();
3082 Если (!CurrentRundown)
3084   Завершает вызов без значения
3088 Объявляет — FAvaRundownPage& ManagedPage = CurrentRundown->GetPage(ManagedPageId);
3089 Если (!ManagedPage.IsValidPage())
3091   Завершает вызов без значения
3094 Объявляет — constexpr bool bIsDefault = false;
3095 Объявляет — FAvaPlayableRemoteControlValues NewValues;
3097 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedHandles.Instances)
3099   Если (ManagedInstance->GetRemoteControlPreset())
3101     Объявляет — FAvaPlayableRemoteControlValues Values;
3102     Вызывает Values.CopyFrom(ManagedInstance->GetRemoteControlPreset(), bIsDefault)
3103     Вызывает NewValues.Merge(Values)
3109 Объявляет — EAvaPlayableRemoteControlChanges RemoteControlChanges = ManagedPage.UpdateRemoteControlValues(NewValues, bIsDefault);
3112 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& NewValue : NewValues.EntityValues)
3114   Объявляет — const FAvaPlayableRemoteControlValue* ExistingValue = ManagedPage.GetRemoteControlEntityValue(NewValue.Key);
3116   Если (ExistingValue && !NewValue.Value.IsSameValueAs(*ExistingValue))
3118     Вызывает ManagedPage.SetRemoteControlEntityValue(NewValue.Key, NewValue.Value)
3119     Обновляет RemoteControlChanges операцией |= с EAvaPlayableRemoteControlChanges::EntityValues
3122 Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlValue>& NewValue : NewValues.ControllerValues)
3124   Объявляет — const FAvaPlayableRemoteControlValue* ExistingValue = ManagedPage.GetRemoteControlControllerValue(NewValue.Key);
3126   Если (ExistingValue && !NewValue.Value.IsSameValueAs(*ExistingValue))
3128     Вызывает ManagedPage.SetRemoteControlControllerValue(NewValue.Key, NewValue.Value)
3129     Обновляет RemoteControlChanges операцией |= с EAvaPlayableRemoteControlChanges::ControllerValues
3133 Если (RemoteControlChanges != EAvaPlayableRemoteControlChanges::None)
3135   Вызывает CurrentRundown->NotifyPageRemoteControlValueChanged(ManagedPageId, RemoteControlChanges)
```

<a id="sym-837407"></a>

## FAvaRundownServer::FPlaybackCommandContext::~FPlaybackCommandContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3139 · function

```
FAvaRundownServer::FPlaybackCommandContext::~FPlaybackCommandContext()
```

Границы Ctags · строки 3139–3148

```
3141 Объявляет — TSharedPtr<FRundownEntry> PreviousRundownEntry = CurrentRundownEntry;
3142 Объявляет — UAvaRundown* PreviousRundown = GetCurrentRundown();
3145 Вызывает CurrentRundownEntry.Reset()
3147 Вызывает ClosePlaybackContext(PreviousRundown)
```

<a id="sym-837408"></a>

## FAvaRundownServer::FPlaybackCommandContext::SetCurrentRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3150 · function

```
void FAvaRundownServer::FPlaybackCommandContext::SetCurrentRundown(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath,const TSharedPtr<FRundownEntry> & InRundownEntry)
```

Границы Ctags · строки 3150–3167

```
3152 Объявляет — TSharedPtr<FRundownEntry> PreviousRundownEntry = CurrentRundownEntry;
3153 Объявляет — UAvaRundown* PreviousRundown = GetCurrentRundown();
3156 Если (InRundownServer)
3158   Вызывает InRundownServer->NotifyPlaybackContextSwitch(GetCurrentRundownPath(), InRundownPath)
3161 Вызывает FCommandContext::SetCurrentRundown(InRundownServer, InRundownPath, InRundownEntry)
3163 Вызывает ClosePlaybackContext(PreviousRundown)
3166 Вызывает InitializePlaybackContext()
```

<a id="sym-837409"></a>

## FAvaRundownServer::FPlaybackCommandContext::InitializePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3169 · function

```
void FAvaRundownServer::FPlaybackCommandContext::InitializePlaybackContext()
```

Границы Ctags · строки 3169–3175

```
3171 Если (UAvaRundown* CurrentRundown = GetCurrentRundown())
3173   Вызывает CurrentRundown->InitializePlaybackContext()
```

<a id="sym-837410"></a>

## FAvaRundownServer::FPlaybackCommandContext::ClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.cpp, строка 3177 · function

```
void FAvaRundownServer::FPlaybackCommandContext::ClosePlaybackContext(UAvaRundown * InRundownToClose)
```

Границы Ctags · строки 3177–3183

```
3179 Если (InRundownToClose && InRundownToClose->CanClosePlaybackContext())
3181   Вызывает InRundownToClose->ClosePlaybackContext(/*bInStopAllPages*/ true)
```

<a id="sym-837411"></a>

## FAvaRundownServer::FAvaRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 27 · prototype

```
FAvaRundownServer::FAvaRundownServer()
```

[Разбор связанной реализации](symbols-0838.md#sym-837302)

<a id="sym-837412"></a>

## FAvaRundownServer::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 31 · function

```
const FString & FAvaRundownServer::GetName() const
```

Границы Ctags · строки 31–31

```
31 Возвращает HostName
```

<a id="sym-837413"></a>

## FAvaRundownServer::GetMessageAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 32 · prototype

```
const FMessageAddress & FAvaRundownServer::GetMessageAddress() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837304)

<a id="sym-837414"></a>

## FAvaRundownServer::GetClientAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 33 · function

```
TArray<FMessageAddress> FAvaRundownServer::GetClientAddresses() const
```

AST · строки 33–33

```
33 Возвращает ClientAddresses
```

<a id="sym-837415"></a>

## FAvaRundownServer::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 37 · prototype

```
void FAvaRundownServer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0838.md#sym-837305)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-837416"></a>

## FAvaRundownServer::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 38 · prototype

```
FString FAvaRundownServer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837306)

<a id="sym-837417"></a>

## FAvaRundownServer::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 41 · prototype

```
void FAvaRundownServer::Init(const FString & InAssignedHostName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837307)

<a id="sym-837418"></a>

## FAvaRundownServer::SetupPlaybackDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 43 · prototype

```
void FAvaRundownServer::SetupPlaybackDelegates()
```

[Разбор связанной реализации](symbols-0838.md#sym-837308)

<a id="sym-837419"></a>

## FAvaRundownServer::SetupBroadcastDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 44 · prototype

```
void FAvaRundownServer::SetupBroadcastDelegates(UAvaBroadcast * InBroadcast)
```

[Разбор связанной реализации](symbols-0838.md#sym-837309)

<a id="sym-837420"></a>

## FAvaRundownServer::SetupEditorDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 45 · prototype

```
void FAvaRundownServer::SetupEditorDelegates()
```

[Разбор связанной реализации](symbols-0838.md#sym-837310)

<a id="sym-837421"></a>

## FAvaRundownServer::RemovePlaybackDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 46 · prototype

```
void FAvaRundownServer::RemovePlaybackDelegates() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837311)

<a id="sym-837422"></a>

## FAvaRundownServer::RemoveBroadcastDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 47 · prototype

```
void FAvaRundownServer::RemoveBroadcastDelegates(UAvaBroadcast * InBroadcast) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837312)

<a id="sym-837423"></a>

## FAvaRundownServer::RemoveEditorDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 48 · prototype

```
void FAvaRundownServer::RemoveEditorDelegates() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837313)

<a id="sym-837424"></a>

## FAvaRundownServer::OnPagesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 50 · prototype

```
void FAvaRundownServer::OnPagesChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,EAvaRundownPageChanges InChange) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837315)

<a id="sym-837425"></a>

## FAvaRundownServer::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 51 · prototype

```
void FAvaRundownServer::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837314)

<a id="sym-837426"></a>

## FAvaRundownServer::PageBlueprintChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 52 · prototype

```
void FAvaRundownServer::PageBlueprintChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const FString & InBlueprintPath) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837317)

<a id="sym-837427"></a>

## FAvaRundownServer::PageStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 53 · prototype

```
void FAvaRundownServer::PageStatusChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837316)

<a id="sym-837428"></a>

## FAvaRundownServer::PageChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 54 · prototype

```
void FAvaRundownServer::PageChannelChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837318)

<a id="sym-837429"></a>

## FAvaRundownServer::PageNameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 55 · prototype

```
void FAvaRundownServer::PageNameChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,bool bInFriendlyName) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837319)

<a id="sym-837430"></a>

## FAvaRundownServer::PageAnimSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 56 · prototype

```
void FAvaRundownServer::PageAnimSettingsChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837320)

<a id="sym-837431"></a>

## FAvaRundownServer::OnBroadcastChannelListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 57 · prototype

```
void FAvaRundownServer::OnBroadcastChannelListChanged(const FAvaBroadcastProfile & InProfile) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837321)

<a id="sym-837432"></a>

## FAvaRundownServer::OnBroadcastChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 58 · prototype

```
void FAvaRundownServer::OnBroadcastChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837322)

<a id="sym-837433"></a>

## FAvaRundownServer::OnAssetAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 59 · prototype

```
void FAvaRundownServer::OnAssetAdded(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837323)

<a id="sym-837434"></a>

## FAvaRundownServer::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 60 · prototype

```
void FAvaRundownServer::OnAssetRemoved(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837324)

<a id="sym-837435"></a>

## FAvaRundownServer::OnAssetsPreDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 61 · prototype

```
void FAvaRundownServer::OnAssetsPreDelete(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0838.md#sym-837325)

<a id="sym-837436"></a>

## FAvaRundownServer::OnPlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 62 · prototype

```
void FAvaRundownServer::OnPlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0838.md#sym-837399)

<a id="sym-837437"></a>

## FAvaRundownServer::OnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 63 · prototype

```
void FAvaRundownServer::OnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InSequenceEvent)
```

[Разбор связанной реализации](symbols-0838.md#sym-837400)

<a id="sym-837438"></a>

## FAvaRundownServer::OnPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 64 · prototype

```
void FAvaRundownServer::OnPlayableTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InPlayableTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

[Разбор связанной реализации](symbols-0838.md#sym-837401)

<a id="sym-837439"></a>

## FAvaRundownServer::OnPageTransitionRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 65 · prototype

```
void FAvaRundownServer::OnPageTransitionRemoved(UAvaRundown * InRundown,UAvaRundownPageTransition * InPageTransition)
```

[Разбор связанной реализации](symbols-0838.md#sym-837402)

<a id="sym-837440"></a>

## FAvaRundownServer::OnCanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 66 · prototype

```
void FAvaRundownServer::OnCanClosePlaybackContext(const UAvaRundown * InRundown,bool & bOutResult) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837403)

<a id="sym-837441"></a>

## FAvaRundownServer::HandleRundownPing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 69 · prototype

```
void FAvaRundownServer::HandleRundownPing(const FAvaRundownPing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837326)

Комментарий исходника

```
Rundown message handlers
```

<a id="sym-837442"></a>

## FAvaRundownServer::HandleGetRundownServerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 70 · prototype

```
void FAvaRundownServer::HandleGetRundownServerInfo(const FAvaRundownGetServerInfo & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837327)

<a id="sym-837443"></a>

## FAvaRundownServer::HandleGetPlayableAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 71 · prototype

```
void FAvaRundownServer::HandleGetPlayableAssets(const FAvaRundownGetPlayableAssets & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837328)

<a id="sym-837444"></a>

## FAvaRundownServer::HandleGetRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 72 · prototype

```
void FAvaRundownServer::HandleGetRundowns(const FAvaRundownGetRundowns & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837329)

<a id="sym-837445"></a>

## FAvaRundownServer::HandleLoadRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 73 · prototype

```
void FAvaRundownServer::HandleLoadRundown(const FAvaRundownLoadRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837330)

<a id="sym-837446"></a>

## FAvaRundownServer::HandleCreateRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 74 · prototype

```
void FAvaRundownServer::HandleCreateRundown(const FAvaRundownCreateRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837331)

<a id="sym-837447"></a>

## FAvaRundownServer::HandleDeleteRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 75 · prototype

```
void FAvaRundownServer::HandleDeleteRundown(const FAvaRundownDeleteRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837332)

<a id="sym-837448"></a>

## FAvaRundownServer::HandleImportRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 76 · prototype

```
void FAvaRundownServer::HandleImportRundown(const FAvaRundownImportRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837333)

<a id="sym-837449"></a>

## FAvaRundownServer::HandleExportRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 77 · prototype

```
void FAvaRundownServer::HandleExportRundown(const FAvaRundownExportRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837334)

<a id="sym-837450"></a>

## FAvaRundownServer::HandleSaveRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 78 · prototype

```
void FAvaRundownServer::HandleSaveRundown(const FAvaRundownSaveRundown & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837335)

<a id="sym-837451"></a>

## FAvaRundownServer::HandleGetPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 79 · prototype

```
void FAvaRundownServer::HandleGetPages(const FAvaRundownGetPages & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837336)

<a id="sym-837452"></a>

## FAvaRundownServer::HandleCreatePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 80 · prototype

```
void FAvaRundownServer::HandleCreatePage(const FAvaRundownCreatePage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837337)

<a id="sym-837453"></a>

## FAvaRundownServer::HandleCreateTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 81 · prototype

```
void FAvaRundownServer::HandleCreateTemplate(const FAvaRundownCreateTemplate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837340)

<a id="sym-837454"></a>

## FAvaRundownServer::HandleCreateComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 82 · prototype

```
void FAvaRundownServer::HandleCreateComboTemplate(const FAvaRundownCreateComboTemplate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837343)

<a id="sym-837455"></a>

## FAvaRundownServer::HandleDeletePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 83 · prototype

```
void FAvaRundownServer::HandleDeletePage(const FAvaRundownDeletePage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837338)

<a id="sym-837456"></a>

## FAvaRundownServer::HandleDeleteTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 84 · prototype

```
void FAvaRundownServer::HandleDeleteTemplate(const FAvaRundownDeleteTemplate & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837339)

<a id="sym-837457"></a>

## FAvaRundownServer::HandleChangeTemplateBP

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 85 · prototype

```
void FAvaRundownServer::HandleChangeTemplateBP(const FAvaRundownChangeTemplateBP & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837344)

<a id="sym-837458"></a>

## FAvaRundownServer::HandleGetPageDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 86 · prototype

```
void FAvaRundownServer::HandleGetPageDetails(const FAvaRundownGetPageDetails & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837345)

<a id="sym-837459"></a>

## FAvaRundownServer::HandleChangePageChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 87 · prototype

```
void FAvaRundownServer::HandleChangePageChannel(const FAvaRundownPageChangeChannel & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837346)

<a id="sym-837460"></a>

## FAvaRundownServer::HandleChangePageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 88 · prototype

```
void FAvaRundownServer::HandleChangePageName(const FAvaRundownChangePageName & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837347)

<a id="sym-837461"></a>

## FAvaRundownServer::HandleUpdatePageFromRCP

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 89 · prototype

```
void FAvaRundownServer::HandleUpdatePageFromRCP(const FAvaRundownUpdatePageFromRCP & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837348)

<a id="sym-837462"></a>

## FAvaRundownServer::HandlePageAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 90 · prototype

```
void FAvaRundownServer::HandlePageAction(const FAvaRundownPageAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837349)

<a id="sym-837463"></a>

## FAvaRundownServer::HandlePagePreviewAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 91 · prototype

```
void FAvaRundownServer::HandlePagePreviewAction(const FAvaRundownPagePreviewAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837350)

<a id="sym-837464"></a>

## FAvaRundownServer::HandlePageActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 92 · prototype

```
void FAvaRundownServer::HandlePageActions(const FAvaRundownPageActions & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837351)

<a id="sym-837465"></a>

## FAvaRundownServer::HandlePagePreviewActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 93 · prototype

```
void FAvaRundownServer::HandlePagePreviewActions(const FAvaRundownPagePreviewActions & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837352)

<a id="sym-837466"></a>

## FAvaRundownServer::HandleTransitionAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 94 · prototype

```
void FAvaRundownServer::HandleTransitionAction(const FAvaRundownTransitionAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837353)

<a id="sym-837467"></a>

## FAvaRundownServer::HandleTransitionLayerAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 95 · prototype

```
void FAvaRundownServer::HandleTransitionLayerAction(const FAvaRundownTransitionLayerAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837355)

<a id="sym-837468"></a>

## FAvaRundownServer::HandleGetProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 98 · prototype

```
void FAvaRundownServer::HandleGetProfiles(const FAvaRundownGetProfiles & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837359)

Комментарий исходника

```
Broadcast message handlers
```

<a id="sym-837469"></a>

## FAvaRundownServer::HandleCreateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 99 · prototype

```
void FAvaRundownServer::HandleCreateProfile(const FAvaRundownCreateProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837360)

<a id="sym-837470"></a>

## FAvaRundownServer::HandleDuplicateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 100 · prototype

```
void FAvaRundownServer::HandleDuplicateProfile(const FAvaRundownDuplicateProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837361)

<a id="sym-837471"></a>

## FAvaRundownServer::HandleRenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 101 · prototype

```
void FAvaRundownServer::HandleRenameProfile(const FAvaRundownRenameProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837362)

<a id="sym-837472"></a>

## FAvaRundownServer::HandleDeleteProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 102 · prototype

```
void FAvaRundownServer::HandleDeleteProfile(const FAvaRundownDeleteProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837363)

<a id="sym-837473"></a>

## FAvaRundownServer::HandleSetCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 103 · prototype

```
void FAvaRundownServer::HandleSetCurrentProfile(const FAvaRundownSetCurrentProfile & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837364)

<a id="sym-837474"></a>

## FAvaRundownServer::HandleGetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 104 · prototype

```
void FAvaRundownServer::HandleGetChannel(const FAvaRundownGetChannel & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837365)

<a id="sym-837475"></a>

## FAvaRundownServer::HandleGetChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 105 · prototype

```
void FAvaRundownServer::HandleGetChannels(const FAvaRundownGetChannels & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837366)

<a id="sym-837476"></a>

## FAvaRundownServer::HandleChannelAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 106 · prototype

```
void FAvaRundownServer::HandleChannelAction(const FAvaRundownChannelAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837367)

<a id="sym-837477"></a>

## FAvaRundownServer::HandleChannelEditAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 107 · prototype

```
void FAvaRundownServer::HandleChannelEditAction(const FAvaRundownChannelEditAction & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837371)

<a id="sym-837478"></a>

## FAvaRundownServer::HandleRenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 108 · prototype

```
void FAvaRundownServer::HandleRenameChannel(const FAvaRundownRenameChannel & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837372)

<a id="sym-837479"></a>

## FAvaRundownServer::HandleAddChannelDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 109 · prototype

```
void FAvaRundownServer::HandleAddChannelDevice(const FAvaRundownAddChannelDevice & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837373)

<a id="sym-837480"></a>

## FAvaRundownServer::HandleEditChannelDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 110 · prototype

```
void FAvaRundownServer::HandleEditChannelDevice(const FAvaRundownEditChannelDevice & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837374)

<a id="sym-837481"></a>

## FAvaRundownServer::HandleRemoveChannelDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 111 · prototype

```
void FAvaRundownServer::HandleRemoveChannelDevice(const FAvaRundownRemoveChannelDevice & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837375)

<a id="sym-837482"></a>

## FAvaRundownServer::HandleGetChannelImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 112 · prototype

```
void FAvaRundownServer::HandleGetChannelImage(const FAvaRundownGetChannelImage & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837368)

<a id="sym-837483"></a>

## FAvaRundownServer::HandleGetChannelQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 113 · prototype

```
void FAvaRundownServer::HandleGetChannelQualitySettings(const FAvaRundownGetChannelQualitySettings & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837376)

<a id="sym-837484"></a>

## FAvaRundownServer::HandleSetChannelQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 114 · prototype

```
void FAvaRundownServer::HandleSetChannelQualitySettings(const FAvaRundownSetChannelQualitySettings & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837377)

<a id="sym-837485"></a>

## FAvaRundownServer::HandleSaveBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 115 · prototype

```
void FAvaRundownServer::HandleSaveBroadcast(const FAvaRundownSaveBroadcast & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837378)

<a id="sym-837486"></a>

## FAvaRundownServer::HandleGetDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 117 · prototype

```
void FAvaRundownServer::HandleGetDevices(const FAvaRundownGetDevices & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837379)

<a id="sym-837487"></a>

## FAvaRundownServer::LogAndSendMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 119 · prototype

```
void FAvaRundownServer::LogAndSendMessage(const FMessageAddress & InSender,int32 InRequestId,ELogVerbosity::Type InVerbosity,const TCHAR * InFormat,...) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837380)

<a id="sym-837488"></a>

## FAvaRundownServer::SendMessage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 120 · prototype

```
void FAvaRundownServer::SendMessage(const FMessageAddress & InSender,int32 InRequestId,ELogVerbosity::Type InVerbosity,const TCHAR * InFormat,...) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837381)

<a id="sym-837489"></a>

## FAvaRundownServer::SendMessageImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 121 · prototype

```
void FAvaRundownServer::SendMessageImpl(const FMessageAddress & InSender,int32 InRequestId,ELogVerbosity::Type InVerbosity,const TCHAR * InMsg) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837382)

<a id="sym-837490"></a>

## FAvaRundownServer::RegisterConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 123 · prototype

```
void FAvaRundownServer::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0838.md#sym-837383)

<a id="sym-837491"></a>

## FAvaRundownServer::ShowStatusCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 125 · prototype

```
void FAvaRundownServer::ShowStatusCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0838.md#sym-837384)

<a id="sym-837492"></a>

## FAvaRundownServer::NotifyPlaybackContextSwitch

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 128 · prototype

```
void FAvaRundownServer::NotifyPlaybackContextSwitch(const FSoftObjectPath & InPreviousRundownPath,const FSoftObjectPath & InNewRundownPath) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837385)

Комментарий исходника

```
Broadcast a rundown playback context switch to all connected clients.
```

<a id="sym-837493"></a>

## FAvaRundownServer::NotifyAssetEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 130 · prototype

```
void FAvaRundownServer::NotifyAssetEvent(const FAssetData & InAssetData,const EAvaRundownAssetEvent InEventType) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837386)

<a id="sym-837494"></a>

## FAvaRundownServer::FinishGetChannelImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 140 · prototype

```
void FAvaRundownServer::FinishGetChannelImage(const FRequestInfo & InRequestInfo,const TSharedPtr<FChannelImage> & InChannelImage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837387)

<a id="sym-837495"></a>

## FAvaRundownServer::HandlePageActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 142 · prototype

```
void FAvaRundownServer::HandlePageActions(const FRequestInfo & InRequestInfo,const TArray<int32> & InPageIds,bool bInIsPreview,FName InPreviewChannelName,EAvaRundownPageActions InAction) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837388)

<a id="sym-837496"></a>

## FAvaRundownServer::FindPagePlayerForInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 145 · prototype

```
UAvaRundownPagePlayer * FAvaRundownServer::FindPagePlayerForInstance(const FAvaPlaybackInstance & InPlaybackInstance) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837398)

<a id="sym-837497"></a>

## FAvaRundownServer::GetOrLoadRundownForEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 150 · prototype

```
UAvaRundown * FAvaRundownServer::GetOrLoadRundownForEdit(const FMessageAddress & InSender,int32 InRequestId,const FString & InRundownPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837389)

Комментарий исходника

```
Helper function to retrieve the appropriate rundown for editing commands.
```

<a id="sym-837498"></a>

## FAvaRundownServer::SendResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 153 · function

```
void FAvaRundownServer::SendResponse(MessageType * InMessage,const FMessageAddress & InRecipient,EMessageFlags InFlags=EMessageFlags::None) const
```

AST · строки 153–159

```
155 Если (MessageEndpoint)
157   Вызывает MessageEndpoint->Send(InMessage, InRecipient)
```

<a id="sym-837499"></a>

## FAvaRundownServer::SendResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 162 · function

```
void FAvaRundownServer::SendResponse(MessageType * InMessage,const TArray<FMessageAddress> & InRecipients,EMessageFlags InFlags=EMessageFlags::None) const
```

AST · строки 162–169

```
164 Если (MessageEndpoint)
166   Вызывает MessageEndpoint->Send(InMessage, MessageType::StaticStruct(), InFlags, nullptr, InRecipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-837500"></a>

## FAvaRundownServer::OnMessageBusNotification

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 171 · prototype

```
void FAvaRundownServer::OnMessageBusNotification(const FMessageBusNotification & InNotification)
```

[Разбор связанной реализации](symbols-0838.md#sym-837390)

<a id="sym-837501"></a>

## FAvaRundownServer::FClientInfo::FClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 185 · function

```
FAvaRundownServer::FClientInfo::FClientInfo(const FMessageAddress & InAddress)
```

AST · строки 185–185

```
185 Инициализирует — : Address(InAddress)
185 Пустое тело функции.
```

<a id="sym-837502"></a>

## FAvaRundownServer::GetClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 194 · function

```
FClientInfo * FAvaRundownServer::GetClientInfo(const FMessageAddress & InAddress) const
```

AST · строки 194–198

```
196 Объявляет — const TSharedPtr<FClientInfo>* ClientInfoPtr = Clients.Find(InAddress);
197 Возвращает ClientInfoPtr ? ClientInfoPtr->Get() : nullptr
```

<a id="sym-837503"></a>

## FAvaRundownServer::GetOrAddClientInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 200 · function

```
FClientInfo & FAvaRundownServer::GetOrAddClientInfo(const FMessageAddress & InAddress)
```

Границы Ctags · строки 200–211

```
202 Если (const TSharedPtr<FClientInfo>* ExistingClientInfo = Clients.Find(InAddress))
204   Возвращает *ExistingClientInfo->Get()
207 Объявляет — const TSharedPtr<FClientInfo> NewClientInfo = MakeShared<FClientInfo>(InAddress);
208 Вызывает Clients.Add(InAddress, NewClientInfo)
209 Вызывает RefreshClientAddresses()
210 Возвращает *NewClientInfo
```

<a id="sym-837504"></a>

## FAvaRundownServer::RefreshClientAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 213 · prototype

```
void FAvaRundownServer::RefreshClientAddresses()
```

[Разбор связанной реализации](symbols-0838.md#sym-837392)

<a id="sym-837505"></a>

## FAvaRundownServer::FRundownEntry::FRundownEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 224 · prototype

```
FAvaRundownServer::FRundownEntry::FRundownEntry(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath)
```

[Разбор связанной реализации](symbols-0838.md#sym-837393)

<a id="sym-837506"></a>

## FAvaRundownServer::FRundownEntry::~FRundownEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 225 · prototype

```
FAvaRundownServer::FRundownEntry::~FRundownEntry()
```

[Разбор связанной реализации](symbols-0838.md#sym-837394)

<a id="sym-837507"></a>

## FAvaRundownServer::FRundownEntry::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 227 · function

```
bool FAvaRundownServer::FRundownEntry::IsValid() const
```

Результат определяет оператор != для левого операнда Rundown и правого операнда nullptr.

AST · строки 227–227

```
227 Возвращает Rundown != nullptr
```

<a id="sym-837508"></a>

## FAvaRundownServer::FRundownEntry::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 228 · function

```
UAvaRundown * FAvaRundownServer::FRundownEntry::GetRundown() const
```

AST · строки 228–228

```
228 Возвращает Rundown
```

<a id="sym-837509"></a>

## FAvaRundownServer::FRundownEntry::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 230 · function

```
void FAvaRundownServer::FRundownEntry::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами Rundown. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает InCollector.AddReferencedObject(Rundown)
```

<a id="sym-837510"></a>

## FAvaRundownServer::CompactLoadedRundownCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 250 · prototype

```
void FAvaRundownServer::CompactLoadedRundownCache()
```

[Разбор связанной реализации](symbols-0838.md#sym-837395)

Комментарий исходника

```
Remove stale rundown entries.
```

<a id="sym-837511"></a>

## FAvaRundownServer::GetOrLoadRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 257 · prototype

```
TSharedPtr<FRundownEntry> FAvaRundownServer::GetOrLoadRundown(const FSoftObjectPath & InRundownPath)
```

Комментарий исходника

```
Returns requested rundown specified by InRundownPath.
Will load it if necessary or return the cached one.
If the new rundown fails to load, the returned value is nullptr.
```

<a id="sym-837512"></a>

## FAvaRundownServer::FCommandContext::~FCommandContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 266 · prototype

```
FAvaRundownServer::FCommandContext::~FCommandContext()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837513"></a>

## FAvaRundownServer::FCommandContext::GetCurrentRundownPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 268 · function

```
const FSoftObjectPath & FAvaRundownServer::FCommandContext::GetCurrentRundownPath() const
```

Границы Ctags · строки 268–271

```
270 Возвращает CurrentRundownPath
```

<a id="sym-837514"></a>

## FAvaRundownServer::FCommandContext::GetCurrentRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 273 · function

```
UAvaRundown * FAvaRundownServer::FCommandContext::GetCurrentRundown() const
```

AST · строки 273–276

```
275 Возвращает CurrentRundownEntry.IsValid() ? CurrentRundownEntry->GetRundown() : nullptr
```

<a id="sym-837515"></a>

## FAvaRundownServer::FCommandContext::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 278 · function

```
void FAvaRundownServer::FCommandContext::Flush(const TSharedPtr<FAvaRundownServer> & InRundownServer)
```

AST · строки 278–281

```
280 Вызывает SetCurrentRundown(InRundownServer, FSoftObjectPath(), nullptr)
```

<a id="sym-837516"></a>

## FAvaRundownServer::FCommandContext::ConditionalFlush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 283 · function

```
void FAvaRundownServer::FCommandContext::ConditionalFlush(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath)
```

AST · строки 283–289

```
285 Если (GetCurrentRundownPath() == InRundownPath)
287   Вызывает Flush(InRundownServer)
```

<a id="sym-837517"></a>

## FAvaRundownServer::FCommandContext::ConditionalFlush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 291 · function

```
void FAvaRundownServer::FCommandContext::ConditionalFlush(const TSharedPtr<FAvaRundownServer> & InRundownServer,const UAvaRundown * InRundown)
```

AST · строки 291–297

```
293 Если (GetCurrentRundown() == InRundown)
295   Вызывает Flush(InRundownServer)
```

<a id="sym-837518"></a>

## FAvaRundownServer::FCommandContext::SetCurrentRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 300 · function

```
void FAvaRundownServer::FCommandContext::SetCurrentRundown(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath,const TSharedPtr<FRundownEntry> & InRundownEntry)
```

AST · строки 300–304

```
302 Записывает в CurrentRundownPath значение InRundownPath
303 Записывает в CurrentRundownEntry значение InRundownEntry
```

<a id="sym-837519"></a>

## FAvaRundownServer::GetOrLoadRundownForContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 322 · prototype

```
UAvaRundown * FAvaRundownServer::GetOrLoadRundownForContext(const FSoftObjectPath & InRundownPath,FCommandContext & InContext)
```

[Разбор связанной реализации](symbols-0838.md#sym-837397)

Комментарий исходника

```
Returns requested rundown specified by InRundownPath. Will load it if necessary or returned the cached one if it is the same.
If the new rundown fails to load, the return value is nullptr, and the previous rundown will remain loaded.
Only one rundown entry can be loaded per context (for now).

@param InRundownPath	Requested rundown path.
@param InContext Command context (either edit or playback).
```

<a id="sym-837520"></a>

## FAvaRundownServer::FEditCommandContext::SetCurrentRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 336 · prototype

```
void FAvaRundownServer::FEditCommandContext::SetCurrentRundown(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath,const TSharedPtr<FRundownEntry> & InRundownEntry)
```

[Разбор связанной реализации](symbols-0838.md#sym-837405)

Комментарий исходника

```
~ Begin FRundownContext
```

<a id="sym-837521"></a>

## FAvaRundownServer::FEditCommandContext::SaveCurrentRemoteControlPresetToPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 345 · prototype

```
void FAvaRundownServer::FEditCommandContext::SaveCurrentRemoteControlPresetToPage(bool bInUnregister)
```

[Разбор связанной реализации](symbols-0838.md#sym-837406)

Комментарий исходника

```
Checks if previous RCP was registered.
If so, save modified values to corresponding page.
This may result in the Rundown to be modified.
Will also unregister RCP from RC Module if requested.
```

<a id="sym-837522"></a>

## FAvaRundownServer::FPlaybackCommandContext::SetCurrentRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 359 · prototype

```
void FAvaRundownServer::FPlaybackCommandContext::SetCurrentRundown(const TSharedPtr<FAvaRundownServer> & InRundownServer,const FSoftObjectPath & InRundownPath,const TSharedPtr<FRundownEntry> & InRundownEntry)
```

[Разбор связанной реализации](symbols-0838.md#sym-837408)

Комментарий исходника

```
~ Begin FRundownContext
```

<a id="sym-837523"></a>

## FAvaRundownServer::FPlaybackCommandContext::InitializePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 362 · prototype

```
void FAvaRundownServer::FPlaybackCommandContext::InitializePlaybackContext()
```

[Разбор связанной реализации](symbols-0838.md#sym-837409)

<a id="sym-837524"></a>

## FAvaRundownServer::FPlaybackCommandContext::ClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServer.h, строка 363 · prototype

```
void FAvaRundownServer::FPlaybackCommandContext::ClosePlaybackContext(UAvaRundown * InRundownToClose)
```

[Разбор связанной реализации](symbols-0838.md#sym-837410)

<a id="sym-837525"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaRundownServerMediaOutputUtils,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-837526"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParsePropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 16 · prototype

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParsePropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

[Разбор связанной реализации](symbols-0838.md#sym-837537)

Комментарий исходника

```
Serialization helper functions
```

<a id="sym-837527"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseElementaryPropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 17 · prototype

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseElementaryPropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

[Разбор связанной реализации](symbols-0838.md#sym-837538)

<a id="sym-837528"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseEnumPropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 18 · prototype

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseEnumPropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

[Разбор связанной реализации](symbols-0838.md#sym-837539)

<a id="sym-837529"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseStructPropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 19 · prototype

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseStructPropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

[Разбор связанной реализации](symbols-0838.md#sym-837540)

<a id="sym-837530"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 22 · prototype

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetProperty(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,const TFieldIterator<FProperty> & InProperty)
```

[Разбор связанной реализации](symbols-0838.md#sym-837541)

Комментарий исходника

```
Helper functions for editing Media Output Devices
```

<a id="sym-837531"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetElementaryProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 23 · prototype

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetElementaryProperty(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,TFieldIterator<FProperty> InProperty)
```

[Разбор связанной реализации](symbols-0838.md#sym-837542)

<a id="sym-837532"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetEnumProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 24 · prototype

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetEnumProperty(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,TFieldIterator<FProperty> InProperty)
```

[Разбор связанной реализации](symbols-0838.md#sym-837543)

<a id="sym-837533"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetStructProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 25 · prototype

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetStructProperties(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,TFieldIterator<FProperty> InProperty)
```

[Разбор связанной реализации](symbols-0838.md#sym-837544)

<a id="sym-837534"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::GetPropertyDisplayNameString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 27 · function

```
FString UE::AvaMedia::RundownServerMediaOutputUtils::Private::GetPropertyDisplayNameString(TFieldIterator<FProperty> InProperty)
```

AST · строки 27–34

```
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Возвращает InProperty->GetDisplayNameText().ToString()
31   Ветка препроцессора — #else
32     Возвращает TEXT("NotAvailable")
```

<a id="sym-837535"></a>

## FAvaRundownServerMediaOutputUtils::SerializeMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 37 · function

```
FString FAvaRundownServerMediaOutputUtils::SerializeMediaOutput(const UMediaOutput * InMediaOutput)
```

AST · строки 37–60

```
39 Объявляет — using namespace UE::AvaMedia::RundownServerMediaOutputUtils::Private;
41 Объявляет — const TSharedPtr<FJsonObject> OutputObject = MakeShareable(new FJsonObject);
43 Вызывает OutputObject->SetStringField(TEXT("Class"), InMediaOutput->GetClass()->GetPathName())
44 Вызывает OutputObject->SetStringField(TEXT("Name"), InMediaOutput->GetName())
46 Объявляет — TArray<TSharedPtr<FJsonValue>> PropertyArray;
47 Цикл — for (TFieldIterator<FProperty> Iterator(InMediaOutput->GetClass()); Iterator; ++Iterator)
49   Вызывает PropertyArray.Add(MakeShareable(new FJsonValueObject(ParsePropertyInfo(Iterator, InMediaOutput))))
52 Объявляет — const TSharedPtr<FJsonObject> PropertiesObject = MakeShareable(new FJsonObject);
53 Вызывает OutputObject->SetArrayField(TEXT("Properties"), PropertyArray)
55 Объявляет — FString OutputString;
56 Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&OutputString);
57 Вызывает FJsonSerializer::Serialize(OutputObject.ToSharedRef(), JsonWriter)
59 Возвращает OutputString
```

<a id="sym-837536"></a>

## FAvaRundownServerMediaOutputUtils::EditMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 62 · function

```
void FAvaRundownServerMediaOutputUtils::EditMediaOutput(UMediaOutput * InMediaOutput,const FString & InDeviceData)
```

AST · строки 62–84

```
64 Объявляет — using namespace UE::AvaMedia::RundownServerMediaOutputUtils::Private;
66 Объявляет — const TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(InDeviceData);
67 Если (TSharedPtr<FJsonObject> NewDeviceData; FJsonSerializer::Deserialize(JsonReader, NewDeviceData))
69   Перебор — for (TArray<TSharedPtr<FJsonValue>> PropertyValues = NewDeviceData->GetArrayField(TEXT("Properties")); TSharedPtr<FJsonValue> PropertyValue : PropertyValues)
72     Объявляет — const TSharedPtr<FJsonObject> PropertyObject = PropertyValue.Get()->AsObject();
74     Цикл — for (TFieldIterator<FProperty> PropertyIterator(InMediaOutput->GetClass()); PropertyIterator; ++PropertyIterator)
77       Если (PropertyObject->GetStringField(TEXT("Name")) == PropertyIterator->GetName())
79         Вызывает SetProperty(InMediaOutput, PropertyObject, PropertyIterator)
```

<a id="sym-837537"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParsePropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 86 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParsePropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

Границы Ctags · строки 86–104

```
89 Объявляет — const FFieldClass* FieldClass = InProperty->GetClass();
90 Если (FieldClass == FIntProperty::StaticClass() || FieldClass == FNameProperty::StaticClass() || FieldClass == FBoolProperty::StaticClass() || FieldClass == FStrProperty::StaticClass())
93   Возвращает ParseElementaryPropertyInfo(InProperty, InOwnerObject)
95 Если (FieldClass == FEnumProperty::StaticClass())
97   Возвращает ParseEnumPropertyInfo(InProperty, InOwnerObject)
99 Если (FieldClass == FStructProperty::StaticClass())
101   Возвращает ParseStructPropertyInfo(InProperty, InOwnerObject)
103 Возвращает MakeShareable(new FJsonObject)
```

<a id="sym-837538"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseElementaryPropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 106 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseElementaryPropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

Границы Ctags · строки 106–152

```
109 Объявляет — const TSharedPtr<FJsonObject> PropertyObject = MakeShareable(new FJsonObject);
110 Если (InProperty->GetClass() == FIntProperty::StaticClass())
112   Объявляет — const FIntProperty* IntProperty = CastField<FIntProperty>(InProperty->GetOwnerProperty());
113   Объявляет — const int32 Value = IntProperty->GetPropertyValue_InContainer(InOwnerObject);
114   Вызывает PropertyObject->SetStringField(TEXT("Name"), InProperty->GetName())
115   Вызывает PropertyObject->SetStringField(TEXT("DisplayName"), GetPropertyDisplayNameString(InProperty))
116   Вызывает PropertyObject->SetStringField(TEXT("Type"), "number")
117   Вызывает PropertyObject->SetNumberField(TEXT("Value"), Value)
119 Иначе
119   Если (InProperty->GetClass() == FBoolProperty::StaticClass())
121     Объявляет — const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty->GetOwnerProperty());
122     Объявляет — const bool Value = BoolProperty->GetPropertyValue_InContainer(InOwnerObject);
123     Вызывает PropertyObject->SetStringField(TEXT("Name"), InProperty->GetName())
124     Вызывает PropertyObject->SetStringField(TEXT("DisplayName"), GetPropertyDisplayNameString(InProperty))
125     Вызывает PropertyObject->SetStringField(TEXT("Type"), "boolean")
126     Вызывает PropertyObject->SetBoolField(TEXT("Value"), Value)
128   Иначе
128     Если (InProperty->GetClass() == FStrProperty::StaticClass())
130       Объявляет — const FStrProperty* TextProperty = CastField<FStrProperty>(InProperty->GetOwnerProperty());
131       Объявляет — const FString Value = TextProperty->GetPropertyValue_InContainer(InOwnerObject);
132       Вызывает PropertyObject->SetStringField(TEXT("Name"), InProperty->GetName())
133       Вызывает PropertyObject->SetStringField(TEXT("DisplayName"), GetPropertyDisplayNameString(InProperty))
134       Вызывает PropertyObject->SetStringField(TEXT("Type"), "string")
135       Вызывает PropertyObject->SetStringField(TEXT("Value"), Value)
137     Иначе
137       Если (InProperty->GetClass() == FNameProperty::StaticClass())
139         Объявляет — const FNameProperty* NameProperty = CastField<FNameProperty>(InProperty->GetOwnerProperty());
140         Объявляет — const FName Value = NameProperty->GetPropertyValue_InContainer(InOwnerObject);
141         Вызывает PropertyObject->SetStringField(TEXT("Name"), InProperty->GetName())
142         Вызывает PropertyObject->SetStringField(TEXT("DisplayName"), GetPropertyDisplayNameString(InProperty))
143         Вызывает PropertyObject->SetStringField(TEXT("Type"), "name")
144         Вызывает PropertyObject->SetStringField(TEXT("Value"), Value.ToString())
146       Иначе
148         Вызывает UE_LOGF(LogAvaRundownServerMediaOutputUtils, Warning, "Property type: %ls is not supported", *InProperty->GetClass()->GetName())
151 Возвращает PropertyObject
```

<a id="sym-837539"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseEnumPropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 154 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseEnumPropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

Границы Ctags · строки 154–181

```
157 Объявляет — using namespace UE::AvaMedia::RundownServerMediaOutputUtils::Private;
159 Объявляет — const TSharedPtr<FJsonObject> PropertyObject = MakeShareable(new FJsonObject);
160 Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty->GetOwnerProperty());
162 Вызывает PropertyObject->SetStringField(TEXT("Name"), InProperty->GetName())
163 Вызывает PropertyObject->SetStringField(TEXT("DisplayName"), GetPropertyDisplayNameString(InProperty))
164 Вызывает PropertyObject->SetStringField(TEXT("Type"), "enum")
165 Вызывает PropertyObject->SetStringField(TEXT("Class"), EnumProperty->GetEnum()->GetName())
167 Объявляет — const int32 MaxIndex = EnumProperty->GetEnum()->NumEnums();
168 Объявляет — TArray<TSharedPtr<FJsonValue>> EnumArray;
169 Цикл — for (int32 Index = 0; Index < MaxIndex; ++Index)
171   Объявляет — const TSharedPtr<FJsonObject> EnumValueObject = MakeShareable(new FJsonObject);
172   Вызывает EnumValueObject->SetStringField(FString::FromInt(Index), *EnumProperty->GetEnum()->GetAuthoredNameStringByIndex(Index))
174   Вызывает EnumArray.Add(MakeShareable(new FJsonValueObject(EnumValueObject)))
175   Вызывает PropertyObject->SetArrayField(TEXT("EnumValues"), EnumArray)
177 Объявляет — const uint8* Value = EnumProperty->ContainerPtrToValuePtr<uint8>(InOwnerObject);
179 Вызывает PropertyObject->SetStringField(TEXT("Value"), *EnumProperty->GetEnum()->GetAuthoredNameStringByValue(*Value))
180 Возвращает PropertyObject
```

<a id="sym-837540"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseStructPropertyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 183 · function

```
TSharedPtr<FJsonObject> UE::AvaMedia::RundownServerMediaOutputUtils::Private::ParseStructPropertyInfo(TFieldIterator<FProperty> InProperty,const void * InOwnerObject)
```

Границы Ctags · строки 183–208

```
186 Объявляет — using namespace UE::AvaMedia::RundownServerMediaOutputUtils::Private;
188 Объявляет — const TSharedPtr<FJsonObject> PropertyObject = MakeShareable(new FJsonObject);
189 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty->GetOwnerProperty());
191 Вызывает PropertyObject->SetStringField(TEXT("Name"), InProperty->GetName())
192 Вызывает PropertyObject->SetStringField(TEXT("DisplayName"), GetPropertyDisplayNameString(InProperty))
193 Вызывает PropertyObject->SetStringField(TEXT("Type"), "struct")
195 Объявляет — const UScriptStruct* Struct = StructProperty->Struct;
196 Вызывает PropertyObject->SetStringField(TEXT("Class"), Struct->GetName())
198 Объявляет — const void* StructPtr = StructProperty->ContainerPtrToValuePtr<void>(InOwnerObject);
200 Объявляет — TArray<TSharedPtr<FJsonValue>> PropertyArray;
201 Цикл — for (TFieldIterator<FProperty> StructIterator(Struct); StructIterator; ++StructIterator)
203   Вызывает PropertyArray.Add(MakeShareable(new FJsonValueObject(ParsePropertyInfo(StructIterator, StructPtr))))
205 Вызывает PropertyObject->SetArrayField(TEXT("StructProperties"), PropertyArray)
207 Возвращает PropertyObject
```

<a id="sym-837541"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 210 · function

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetProperty(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,const TFieldIterator<FProperty> & InProperty)
```

Границы Ctags · строки 210–226

```
213 Если (InPropertyObject->GetStringField(TEXT("Type")) == "number" || InPropertyObject->GetStringField(TEXT("Type")) == "string" || InPropertyObject->GetStringField(TEXT("Type")) == "boolean" || InPropertyObject->GetStringField(TEXT("Type")) == "name")
216   Вызывает SetElementaryProperty(InOwnerObject, InPropertyObject, InProperty)
218 Иначе
218   Если (InPropertyObject->GetStringField(TEXT("Type")) == "enum")
220     Вызывает SetEnumProperty(InOwnerObject, InPropertyObject, InProperty)
222   Иначе
222     Если (InPropertyObject->GetStringField(TEXT("Type")) == "struct")
224       Вызывает SetStructProperties(InOwnerObject, InPropertyObject, InProperty)
```

<a id="sym-837542"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetElementaryProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 228 · function

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetElementaryProperty(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,TFieldIterator<FProperty> InProperty)
```

Границы Ctags · строки 228–251

```
231 Если (InPropertyObject->GetStringField(TEXT("Type")) == "number")
233   Объявляет — const int32 NumberValue = InPropertyObject->GetNumberField(TEXT("Value"));
234   Вызывает InProperty->GetOwnerProperty()->SetValue_InContainer(InOwnerObject, &NumberValue)
236 Иначе
236   Если (InPropertyObject->GetStringField(TEXT("Type")) == "string")
238     Объявляет — const FString StringValue = InPropertyObject->GetStringField(TEXT("Value"));
239     Вызывает InProperty->GetOwnerProperty()->SetValue_InContainer(InOwnerObject, &StringValue)
241   Иначе
241     Если (InPropertyObject->GetStringField(TEXT("Type")) == "boolean")
243       Объявляет — const bool BoolValue = InPropertyObject->GetBoolField(TEXT("Value"));
244       Вызывает InProperty->GetOwnerProperty()->SetValue_InContainer(InOwnerObject, &BoolValue)
246     Иначе
246       Если (InPropertyObject->GetStringField(TEXT("Type")) == "name")
248         Объявляет — const FName NameValue = FName(InPropertyObject->GetStringField(TEXT("Value")));
249         Вызывает InProperty->GetOwnerProperty()->SetValue_InContainer(InOwnerObject, &NameValue)
```

<a id="sym-837543"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetEnumProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 253 · function

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetEnumProperty(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,TFieldIterator<FProperty> InProperty)
```

Границы Ctags · строки 253–262

```
256 Объявляет — const FString ValueName = InPropertyObject->GetStringField(TEXT("Value"));
258 Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>( InProperty->GetOwnerProperty());
260 Объявляет — const int32 EnumValue = EnumProperty->GetEnum()->GetValueByName(FName(ValueName));
261 Вызывает EnumProperty->GetOwnerProperty()->SetValue_InContainer(InOwnerObject, &EnumValue)
```

<a id="sym-837544"></a>

## UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetStructProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/AvaRundownServerMediaOutputUtils.cpp, строка 264 · function

```
void UE::AvaMedia::RundownServerMediaOutputUtils::Private::SetStructProperties(void * InOwnerObject,const TSharedPtr<FJsonObject> & InPropertyObject,TFieldIterator<FProperty> InProperty)
```

Границы Ctags · строки 264–286

```
267 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>( InProperty->GetOwnerProperty());
270 Объявляет — const UScriptStruct* Struct = StructProperty->Struct;
271 Объявляет — void* StructPtr = StructProperty->ContainerPtrToValuePtr<void>(InOwnerObject);
273 Перебор — for (TArray<TSharedPtr<FJsonValue>> StructPropertyValues = InPropertyObject->GetArrayField(TEXT("StructProperties")); TSharedPtr<FJsonValue> StructPropertyValue : StructPropertyValues)
276   Объявляет — const TSharedPtr<FJsonObject> StructPropertyObject = StructPropertyValue.Get()->AsObject();
278   Цикл — for (TFieldIterator<FProperty> StructIterator(Struct); StructIterator; ++StructIterator)
280     Если (StructPropertyObject->GetStringField(TEXT("Name")) == StructIterator->GetName())
282       Вызывает SetProperty(StructPtr, StructPropertyObject, StructIterator)
```

<a id="sym-837545"></a>

## FAvaRundownPageCommandSetSpawnPoint::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.cpp, строка 7 · function

```
FText FAvaRundownPageCommandSetSpawnPoint::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "Command_Description", "Set Spawn Point". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает LOCTEXT("Command_Description", "Set Spawn Point")
```

<a id="sym-837546"></a>

## FAvaRundownPageCommandSetSpawnPoint::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.cpp, строка 12 · function

```
bool FAvaRundownPageCommandSetSpawnPoint::HasTransitionLogic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–15

```
14 Возвращает false
```

<a id="sym-837547"></a>

## FAvaRundownPageCommandSetSpawnPoint::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.cpp, строка 17 · function

```
FString FAvaRundownPageCommandSetSpawnPoint::GetTransitionLayerString(const FString & InSeparator) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("")
```

<a id="sym-837548"></a>

## FAvaRundownPageCommandSetSpawnPoint::CanExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.cpp, строка 22 · function

```
bool FAvaRundownPageCommandSetSpawnPoint::CanExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-837549"></a>

## FAvaRundownPageCommandSetSpawnPoint::ExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.cpp, строка 27 · function

```
bool FAvaRundownPageCommandSetSpawnPoint::ExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString & OutLoadOptions) const
```

AST · строки 27–31

```
29 Обновляет OutLoadOptions операцией += с FString::Printf(TEXT(" -SpawnPointTag=\"%s\""), *SpawnPointTag.ToString())
30 Возвращает true
```

<a id="sym-837550"></a>

## FAvaRundownPageCommandSetSpawnPoint::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.h, строка 20 · prototype

```
FText FAvaRundownPageCommandSetSpawnPoint::GetDescription() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837545)

Комментарий исходника

```
~ Begin FAvaRundownPageCommand
```

<a id="sym-837551"></a>

## FAvaRundownPageCommandSetSpawnPoint::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.h, строка 21 · prototype

```
bool FAvaRundownPageCommandSetSpawnPoint::HasTransitionLogic() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837546)

<a id="sym-837552"></a>

## FAvaRundownPageCommandSetSpawnPoint::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.h, строка 22 · prototype

```
FString FAvaRundownPageCommandSetSpawnPoint::GetTransitionLayerString(const FString & InSeparator) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837547)

<a id="sym-837553"></a>

## FAvaRundownPageCommandSetSpawnPoint::CanExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.h, строка 23 · prototype

```
bool FAvaRundownPageCommandSetSpawnPoint::CanExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837548)

<a id="sym-837554"></a>

## FAvaRundownPageCommandSetSpawnPoint::ExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetSpawnPoint.h, строка 24 · prototype

```
bool FAvaRundownPageCommandSetSpawnPoint::ExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString & OutLoadOptions) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837549)

<a id="sym-837555"></a>

## FAvaRundownPageCommandSetTransform::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.cpp, строка 7 · function

```
FText FAvaRundownPageCommandSetTransform::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "Command_Description", "Set Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает LOCTEXT("Command_Description", "Set Transform")
```

<a id="sym-837556"></a>

## FAvaRundownPageCommandSetTransform::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.cpp, строка 12 · function

```
bool FAvaRundownPageCommandSetTransform::HasTransitionLogic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–15

```
14 Возвращает false
```

<a id="sym-837557"></a>

## FAvaRundownPageCommandSetTransform::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.cpp, строка 17 · function

```
FString FAvaRundownPageCommandSetTransform::GetTransitionLayerString(const FString & InSeparator) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("")
```

<a id="sym-837558"></a>

## FAvaRundownPageCommandSetTransform::CanExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.cpp, строка 22 · function

```
bool FAvaRundownPageCommandSetTransform::CanExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-837559"></a>

## FAvaRundownPageCommandSetTransform::ExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.cpp, строка 27 · function

```
bool FAvaRundownPageCommandSetTransform::ExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString & OutLoadOptions) const
```

AST · строки 27–31

```
29 Обновляет OutLoadOptions операцией += с FString::Printf(TEXT(" -Transform=\"%s\""), *Transform.ToString())
30 Возвращает true
```

<a id="sym-837560"></a>

## FAvaRundownPageCommandSetTransform::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.h, строка 20 · prototype

```
FText FAvaRundownPageCommandSetTransform::GetDescription() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837555)

Комментарий исходника

```
~ Begin FAvaRundownPageCommand
```

<a id="sym-837561"></a>

## FAvaRundownPageCommandSetTransform::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.h, строка 21 · prototype

```
bool FAvaRundownPageCommandSetTransform::HasTransitionLogic() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837556)

<a id="sym-837562"></a>

## FAvaRundownPageCommandSetTransform::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.h, строка 22 · prototype

```
FString FAvaRundownPageCommandSetTransform::GetTransitionLayerString(const FString & InSeparator) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837557)

<a id="sym-837563"></a>

## FAvaRundownPageCommandSetTransform::CanExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.h, строка 23 · prototype

```
bool FAvaRundownPageCommandSetTransform::CanExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837558)

<a id="sym-837564"></a>

## FAvaRundownPageCommandSetTransform::ExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandSetTransform.h, строка 24 · prototype

```
bool FAvaRundownPageCommandSetTransform::ExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString & OutLoadOptions) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837559)

<a id="sym-837565"></a>

## UE::AvaMedia::RundownPageCommandStopLayers::Private::IsEmpty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 17 · function

```
bool UE::AvaMedia::RundownPageCommandStopLayers::Private::IsEmpty(const FAvaTagHandleContainer & InLayers)
```

AST · строки 17–20

```
19 Возвращает InLayers.GetTagIds().IsEmpty() || InLayers.Source == nullptr
```

<a id="sym-837566"></a>

## UE::AvaMedia::RundownPageCommandStopLayers::Private::GetLayersString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 22 · function

```
FString UE::AvaMedia::RundownPageCommandStopLayers::Private::GetLayersString(const FAvaTagHandleContainer & InLayers,const FString & InLayerPrefix,const FString & InSeparator)
```

AST · строки 22–36

```
24 Объявляет — FString LayersString;
25 Вызывает LayersString.Reserve(64)
26 Перебор — for (const FAvaTagId& TagId : InLayers.GetTagIds())
28   Если (!LayersString.IsEmpty())
30     Обновляет LayersString операцией += с InSeparator
32   Обновляет LayersString операцией += с InLayerPrefix
33   Обновляет LayersString операцией += с InLayers.Source->GetTagName(TagId).ToString()
35 Возвращает LayersString
```

<a id="sym-837567"></a>

## UE::AvaMedia::RundownPageCommandStopLayers::Private::Overlaps

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 38 · function

```
bool UE::AvaMedia::RundownPageCommandStopLayers::Private::Overlaps(const FAvaTagHandleContainer & InLayers,const FAvaTagHandle & InOther)
```

AST · строки 38–48

```
40 Перебор — for (const FAvaTagId& TagId : InLayers.GetTagIds())
42   Если (FAvaTagHandle(InLayers.Source, TagId).Overlaps(InOther))
44     Возвращает true
47 Возвращает false
```

<a id="sym-837568"></a>

## FAvaRundownPageCommandStopLayers::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 51 · function

```
FText FAvaRundownPageCommandStopLayers::GetDescription() const
```

AST · строки 51–55

```
53 Объявляет — using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private;
54 Возвращает FText::Format(LOCTEXT("Command_Description", "Stop Layers: {0}"), FText::FromString(GetLayersString(Layers, TEXT(""), TEXT(", "))))
```

<a id="sym-837569"></a>

## FAvaRundownPageCommandStopLayers::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 57 · function

```
bool FAvaRundownPageCommandStopLayers::HasTransitionLogic() const
```

AST · строки 57–61

```
59 Объявляет — using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private;
60 Возвращает !IsEmpty(Layers)
```

<a id="sym-837570"></a>

## FAvaRundownPageCommandStopLayers::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 63 · function

```
FString FAvaRundownPageCommandStopLayers::GetTransitionLayerString(const FString & InSeparator) const
```

AST · строки 63–68

```
66 Объявляет — using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private;
67 Возвращает GetLayersString(Layers, TEXT("-"), InSeparator)
```

<a id="sym-837571"></a>

## FAvaRundownPageCommandStopLayers::CanExecuteOnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 70 · function

```
bool FAvaRundownPageCommandStopLayers::CanExecuteOnPlay(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

AST · строки 70–109

```
72 Объявляет — using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private;
73 Если (IsEmpty(Layers))
75   Если (OutFailureReason)
77     Записывает в *OutFailureReason значение TEXT("Stop Layers: no layers defined in command.")
79   Возвращает false
83 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : InContext.Rundown.GetPagePlayers())
85   Если (!PagePlayer || PagePlayer->ChannelFName != InContext.ChannelName)
87     Переходит к следующей итерации — continue;
90   Объявляет — bool bLayerOverlap = false;
91   Вызывает PagePlayer->ForEachInstancePlayer([this, &bLayerOverlap](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private; bLayerOverlap |= Overlaps(Layers, InInstancePlayer->TransitionLayer); })
98   Если (bLayerOverlap)
100     Возвращает true
104 Если (OutFailureReason)
106   Записывает в *OutFailureReason значение TEXT("Stop Layers: no currently playing pages overlaps with defined layers.")
108 Возвращает false
```

<a id="sym-837572"></a>

## FAvaRundownPageCommandStopLayers::CanExecuteOnPlay::__anon7732fa660102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 92 · function

```
FAvaRundownPageCommandStopLayers::CanExecuteOnPlay::__anon7732fa660102(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [this, &bLayerOverlap]
93 Объявляет — using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private;
94 Обновляет bLayerOverlap операцией |= с Overlaps(Layers, InInstancePlayer->TransitionLayer)
```

<a id="sym-837573"></a>

## FAvaRundownPageCommandStopLayers::ExecuteOnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.cpp, строка 111 · function

```
bool FAvaRundownPageCommandStopLayers::ExecuteOnPlay(FAvaRundownPageTransitionBuilder & InTransitionBuilder,FAvaRundownPageCommandContext & InContext) const
```

AST · строки 111–128

```
113 Объявляет — using namespace UE::AvaMedia::RundownPageCommandStopLayers::Private;
114 Если (IsEmpty(Layers))
116   Возвращает false
119 Если (UAvaRundownPageTransition* Transition = InTransitionBuilder.FindOrAddTransition(InContext.ChannelName))
121   Перебор — for (const FAvaTagId& TagId : Layers.GetTagIds())
123     Вызывает FAvaRundownPlaybackUtils::AddTagHandleUnique(Transition->ExitLayers, FAvaTagHandle(Layers.Source, TagId))
125   Возвращает true
127 Возвращает false
```

<a id="sym-837574"></a>

## FAvaRundownPageCommandStopLayers::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.h, строка 16 · prototype

```
FText FAvaRundownPageCommandStopLayers::GetDescription() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837568)

Комментарий исходника

```
~ Begin FAvaRundownPageCommand
```

<a id="sym-837575"></a>

## FAvaRundownPageCommandStopLayers::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.h, строка 17 · prototype

```
bool FAvaRundownPageCommandStopLayers::HasTransitionLogic() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837569)

<a id="sym-837576"></a>

## FAvaRundownPageCommandStopLayers::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.h, строка 18 · prototype

```
FString FAvaRundownPageCommandStopLayers::GetTransitionLayerString(const FString & InSeparator) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837570)

<a id="sym-837577"></a>

## FAvaRundownPageCommandStopLayers::CanExecuteOnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.h, строка 19 · prototype

```
bool FAvaRundownPageCommandStopLayers::CanExecuteOnPlay(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837571)

<a id="sym-837578"></a>

## FAvaRundownPageCommandStopLayers::ExecuteOnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Commands/AvaRundownPageCommandStopLayers.h, строка 20 · prototype

```
bool FAvaRundownPageCommandStopLayers::ExecuteOnPlay(FAvaRundownPageTransitionBuilder & InTransitionBuilder,FAvaRundownPageCommandContext & InContext) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837573)

<a id="sym-837579"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 16 · function

```
UAvaPlayable * UE::AvaMedia::Rundown::PageTransition::Private::GetPlayable(const UAvaRundownPlaybackInstancePlayer * InInstancePlayer)
```

AST · строки 16–19

```
18 Возвращает InInstancePlayer ? InInstancePlayer->GetFirstPlayable() : nullptr
```

<a id="sym-837580"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 21 · function

```
UAvaPlayable * UE::AvaMedia::Rundown::PageTransition::Private::GetPlayable(const UAvaRundownPagePlayer * InPagePlayer,int32 InIndex)
```

AST · строки 21–24

```
23 Возвращает InPagePlayer ? GetPlayable(InPagePlayer->GetInstancePlayer(InIndex)) : nullptr
```

<a id="sym-837581"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 26 · function

```
UAvaPlaybackGraph * UE::AvaMedia::Rundown::PageTransition::Private::GetPlayback(const UAvaRundownPlaybackInstancePlayer * InInstancePlayer)
```

Выбирает возвращаемое выражение по условию InInstancePlayer. При истинном условии вычисляется InInstancePlayer->Playback, при ложном — nullptr.

AST · строки 26–29

```
28 Возвращает InInstancePlayer ? InInstancePlayer->Playback : nullptr
```

<a id="sym-837582"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 31 · function

```
UAvaPlaybackGraph * UE::AvaMedia::Rundown::PageTransition::Private::GetPlayback(const UAvaRundownPagePlayer * InPagePlayer,int32 InIndex)
```

AST · строки 31–34

```
33 Возвращает InPagePlayer ? GetPlayback(InPagePlayer->GetInstancePlayer(InIndex)) : nullptr
```

<a id="sym-837583"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 36 · function

```
TSharedPtr<FAvaPlayableRemoteControlValues> UE::AvaMedia::Rundown::PageTransition::Private::GetRemoteControlValues(const UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 36–47

```
38 Если (UAvaRundown* Rundown = InPagePlayer->GetRundown())
40   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(InPagePlayer->PageId);
41   Если (Page.IsValidPage())
43     Возвращает MakeShared<FAvaPlayableRemoteControlValues>(Page.GetRemoteControlValues())
46 Возвращает nullptr
```

<a id="sym-837584"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPrettyInstancePlayerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 49 · function

```
FString UE::AvaMedia::Rundown::PageTransition::Private::GetPrettyInstancePlayerInfo(const UAvaRundownPlaybackInstancePlayer * InInstancePlayer)
```

AST · строки 49–58

```
51 Если (InInstancePlayer)
53   Возвращает FString::Printf(TEXT("Id: %s, Asset: %s"), *InInstancePlayer->GetPlaybackInstanceId().ToString(), *InInstancePlayer->SourceAssetPath.ToString())
57 Возвращает FString(TEXT("Invalid"))
```

<a id="sym-837585"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPrettyPagePlayerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 60 · function

```
FString UE::AvaMedia::Rundown::PageTransition::Private::GetPrettyPagePlayerInfo(const UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 60–68

```
62 Объявляет — FString Info = FString::Printf(TEXT("Channel: %s"), *InPagePlayer->ChannelName);
63 Вызывает InPagePlayer->ForEachInstancePlayer([&Info](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { Info += FString::Printf(TEXT(", Instance {%s}"), *GetPrettyInstancePlayerInfo(InInstancePlayer)); })
67 Возвращает Info
```

<a id="sym-837586"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::GetPrettyPagePlayerInfo::__anon4baf29550102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 64 · function

```
UE::AvaMedia::Rundown::PageTransition::Private::GetPrettyPagePlayerInfo::__anon4baf29550102(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&Info]
65 Обновляет Info операцией += с FString::Printf(TEXT(", Instance {%s}"), *GetPrettyInstancePlayerInfo(InInstancePlayer))
```

<a id="sym-837587"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::FindInstancePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 70 · function

```
UAvaRundownPlaybackInstancePlayer * UE::AvaMedia::Rundown::PageTransition::Private::FindInstancePlayerForPlayable(const UAvaPlayable * InPlayable,const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>> & InPagePlayersWeak)
```

AST · строки 70–83

```
72 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPagePlayersWeak)
74   Если (const UAvaRundownPagePlayer* PagePlayer = PlayerWeak.Get())
76     Если (UAvaRundownPlaybackInstancePlayer* InstancePlayer = PagePlayer->FindInstancePlayerForPlayable(InPlayable))
78       Возвращает InstancePlayer
82 Возвращает nullptr
```

<a id="sym-837588"></a>

## UE::AvaMedia::Rundown::PageTransition::Private::FindPagePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 85 · function

```
UAvaRundownPagePlayer * UE::AvaMedia::Rundown::PageTransition::Private::FindPagePlayerForPlayable(const UAvaPlayable * InPlayable,const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>> & InPagePlayersWeak)
```

AST · строки 85–96

```
87 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPagePlayersWeak)
89   Объявляет — UAvaRundownPagePlayer* PagePlayer = PlayerWeak.Get();
90   Если (PagePlayer && PagePlayer->HasPlayable(InPlayable))
92     Возвращает PagePlayer
95 Возвращает nullptr
```

<a id="sym-837589"></a>

## UAvaRundownPageTransition::MakeNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 99 · function

```
UAvaRundownPageTransition * UAvaRundownPageTransition::MakeNew(UAvaRundown * InRundown)
```

AST · строки 99–104

```
101 Объявляет — UAvaRundownPageTransition* NewTransition = NewObject<UAvaRundownPageTransition>(InRundown);
102 Записывает в NewTransition->TransitionId значение FGuid::NewGuid()
103 Возвращает NewTransition
```

<a id="sym-837590"></a>

## UAvaRundownPageTransition::AddEnterPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 106 · function

```
bool UAvaRundownPageTransition::AddEnterPage(UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 106–142

```
108 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
110 Если (!InPagePlayer)
112   Возвращает false
116 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : EnterPlayersWeak)
118   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
120     Объявляет — bool bHasLayer = false;
121     Вызывает InPagePlayer->ForEachInstancePlayer([this, &bHasLayer](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { if (CachedTransitionLayers.Contains(InInstancePlayer->TransitionLayer.TagId)) { bHasLayer = true; } })
129     Если (bHasLayer)
131       Вызывает UE_LOGF(LogAvaRundown, Error, "Page Transition \"%ls\" Error: page %d can't be played with page %d because they are on the same layer.", *GetInstanceName(), InPagePlayer->PageId, Player->PageId)
134       Возвращает false
139 Вызывает RegisterEnterPagePlayerEvents(InPagePlayer)
141 Возвращает AddPagePlayer(InPagePlayer, EnterPlayersWeak)
```

<a id="sym-837591"></a>

## UAvaRundownPageTransition::AddEnterPage::__anon4baf29550202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 122 · function

```
UAvaRundownPageTransition::AddEnterPage::__anon4baf29550202(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 122–127

```
121 Захват лямбды — [this, &bHasLayer]
123 Если (CachedTransitionLayers.Contains(InInstancePlayer->TransitionLayer.TagId))
125   Записывает в bHasLayer значение true
```

<a id="sym-837592"></a>

## UAvaRundownPageTransition::AddPlayingPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 144 · function

```
bool UAvaRundownPageTransition::AddPlayingPage(UAvaRundownPagePlayer * InPagePlayer)
```

Возвращает результат AddPagePlayer с аргументами InPagePlayer, PlayingPlayersWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает AddPagePlayer(InPagePlayer, PlayingPlayersWeak)
```

<a id="sym-837593"></a>

## UAvaRundownPageTransition::AddExitPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 149 · function

```
bool UAvaRundownPageTransition::AddExitPage(UAvaRundownPagePlayer * InPagePlayer)
```

Возвращает результат AddPagePlayer с аргументами InPagePlayer, ExitPlayersWeak. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает AddPagePlayer(InPagePlayer, ExitPlayersWeak)
```

<a id="sym-837594"></a>

## UAvaRundownPageTransition::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 154 · function

```
bool UAvaRundownPageTransition::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

AST · строки 154–183

```
156 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
157 Объявляет — bool bAllPlayablesLoaded = true;
158 Объявляет — bool bIsPlayableInThisTransition = false;
160 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : EnterPlayersWeak)
162   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
164     Вызывает Player->ForEachInstancePlayer([InPlayable, &bIsPlayableInThisTransition, &bAllPlayablesLoaded](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { if (const UAvaPlayable* Playable = GetPlayable(InInstancePlayer)) { if (Playable == InPlayable) { bIsPlayableInThisTransition = true; } const EAvaPlayableStatus PlayableStatus = Playable->GetPlayableStatus(); if (PlayableStatus != EAvaPlayableStatus::Loaded && PlayableStatus != EAvaPlayableStatus::Visible) { bAllPlayablesLoaded = false; } } })
182 Возвращает bIsPlayableInThisTransition && !bAllPlayablesLoaded
```

<a id="sym-837595"></a>

## UAvaRundownPageTransition::IsVisibilityConstrained::__anon4baf29550302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 165 · function

```
UAvaRundownPageTransition::IsVisibilityConstrained::__anon4baf29550302(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 165–178

```
164 Захват лямбды — [InPlayable, &bIsPlayableInThisTransition, &bAllPlayablesLoaded]
166 Если (const UAvaPlayable* Playable = GetPlayable(InInstancePlayer))
168   Если (Playable == InPlayable)
170     Записывает в bIsPlayableInThisTransition значение true
172   Объявляет — const EAvaPlayableStatus PlayableStatus = Playable->GetPlayableStatus();
173   Если (PlayableStatus != EAvaPlayableStatus::Loaded && PlayableStatus != EAvaPlayableStatus::Visible)
175     Записывает в bAllPlayablesLoaded значение false
```

<a id="sym-837596"></a>

## UAvaRundownPageTransition::CanStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 185 · function

```
bool UAvaRundownPageTransition::CanStart(bool & bOutShouldDiscard)
```

AST · строки 185–283

```
187 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
188 Если (!AsyncAssetLoader)
191   Записывает в AsyncAssetLoader значение MakeShared<UE::AvaPlayback::Utils::FAsyncAssetLoader>()
192   Объявляет — TSet<FSoftObjectPath> Assets;
194   Объявляет — const UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
196   Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : EnterPlayersWeak)
198     Объявляет — const UAvaRundownPagePlayer* Player = PlayerWeak.Get();
199     Если (!Player)
201       Переходит к следующей итерации — continue;
205     Если (Player->bIsPreview || UE::AvaMedia::PlayableUtils::HasLocalPlay(Broadcast, Player->ChannelFName))
207       Если (const TSharedPtr<const FAvaPlayableRemoteControlValues> Values = GetRemoteControlValues(Player))
209         Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values->ControllerValues, Assets)
210         Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values->EntityValues, Assets)
214   Вызывает AsyncAssetLoader->BeginLoadingAssets(Assets.Array())
217 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : EnterPlayersWeak)
219   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
221     Объявляет — const int32 NumInstancePlayers = Player->GetNumInstancePlayers();
222     Цикл — for (int32 InstancePlayerIndex = 0; InstancePlayerIndex < NumInstancePlayers; ++InstancePlayerIndex)
224       Если (const UAvaPlayable* Playable = GetPlayable(Player, InstancePlayerIndex))
226         Объявляет — const EAvaPlayableStatus PlayableStatus = Playable->GetPlayableStatus();
228         Если (PlayableStatus == EAvaPlayableStatus::Unknown || PlayableStatus == EAvaPlayableStatus::Error)
232           Записывает в bOutShouldDiscard значение true
233           Возвращает false
237         Если (PlayableStatus == EAvaPlayableStatus::Unloaded)
239           Возвращает false
245         Если (!Playable->IsRemoteProxy() && PlayableStatus != EAvaPlayableStatus::Visible)
248           Записывает в bOutShouldDiscard значение false
249           Возвращает false
252         Если (!Playable->IsRemoteProxy() && !Playable->IsReadyToPlay())
255           Записывает в bOutShouldDiscard значение false
256           Возвращает false
259       Иначе
262         Записывает в bOutShouldDiscard значение false
263         Возвращает false
267   Иначе
269     Записывает в bOutShouldDiscard значение true
270     Возвращает false
275 Если (AsyncAssetLoader && !AsyncAssetLoader->IsLoadingCompleted())
277   Записывает в bOutShouldDiscard значение false
278   Возвращает false
281 Записывает в bOutShouldDiscard значение true
282 Возвращает true
```

<a id="sym-837597"></a>

## UAvaRundownPageTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 285 · function

```
void UAvaRundownPageTransition::Start()
```

AST · строки 285–309

```
287 Объявляет — TWeakObjectPtr<UAvaRundownPageTransition> ThisWeak(this);
288 Объявляет — auto StartEventHandler = [ThisWeak]() { if (UAvaRundownPageTransition* This = ThisWeak.Get()) { This->Start_Synchronized(); } };
297 Объявляет — FString StartEventSignature = FString(TEXT("PageTransitionStart_")) + TransitionId.ToString();
299 Если (const UAvaRundown* Rundown = GetRundown())
301   Если (UAvaPlayableGroupManager* GroupManager = Rundown->GetPlaybackManager().GetPlayableGroupManager())
303     Если (!GroupManager->IsSynchronizedEventPushed(StartEventSignature))
305       Вызывает GroupManager->PushSynchronizedEvent(MoveTemp(StartEventSignature), MoveTemp(StartEventHandler))
```

<a id="sym-837598"></a>

## UAvaRundownPageTransition::Start::__anon4baf29550402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 289 · function

```
UAvaRundownPageTransition::Start::__anon4baf29550402()
```

Лямбда AST · строки 289–294

```
288 Захват лямбды — [ThisWeak]
290 Если (UAvaRundownPageTransition* This = ThisWeak.Get())
292   Вызывает This->Start_Synchronized()
```

<a id="sym-837599"></a>

## UAvaRundownPageTransition::Start_Synchronized

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 311 · function

```
void UAvaRundownPageTransition::Start_Synchronized()
```

AST · строки 311–330

```
313 Вызывает RegisterToPlayableTransitionEvent()
316 Вызывает MakePlayableTransition()
318 Объявляет — bool bTransitionStarted = false;
320 Если (PlayableTransition)
322   Вызывает LogDetailedTransitionInfo()
323   Записывает в bTransitionStarted значение PlayableTransition->Start()
326 Если (!bTransitionStarted)
328   Вызывает Stop()
```

<a id="sym-837600"></a>

## UAvaRundownPageTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 332 · function

```
void UAvaRundownPageTransition::Stop()
```

AST · строки 332–372

```
334 Если (PlayableTransition)
336   Вызывает PlayableTransition->Stop()
337   Записывает в PlayableTransition значение nullptr
340 Перебор — for (TWeakObjectPtr<UAvaRundownPagePlayer>& PagePlayerWeak : EnterPlayersWeak)
342   Если (UAvaRundownPagePlayer* PagePlayer = PagePlayerWeak.Get())
344     Вызывает UnregisterEnterPagePlayerEvents(PagePlayer)
348 Вызывает UnregisterFromPlayableTransitionEvent()
350 Если (UAvaRundown* Rundown = GetRundown())
352   Вызывает Rundown->RemovePageTransition(this)
353   Вызывает Rundown->RemoveStoppedPagePlayers()
356   Перебор — for (const TObjectPtr<UAvaRundownPagePlayer>& PagePlayer : Rundown->GetPagePlayers())
358     Вызывает PagePlayer->ForEachInstancePlayer([this, PagePlayer](UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { if (InstancesMarkedForDiscard.Contains(InInstancePlayer->GetPlaybackInstanceId())) { UE_LOGF(LogAvaRundown, Error, "%ls Page Transition \"%ls\" has marked instance \"%ls\" for discard but it is still playing in page %d", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *GetInstanceName(), *InInstancePlayer->GetPlaybackInstanceId().ToString(), PagePlayer->PageId); } })
368 Иначе
370   Вызывает UE_LOGF(LogAvaRundown, Error, "Page Transition \"%ls\" Failed to remove transition: No rundown specified.", *GetInstanceName())
```

<a id="sym-837601"></a>

## UAvaRundownPageTransition::Stop::__anon4baf29550502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 359 · function

```
UAvaRundownPageTransition::Stop::__anon4baf29550502(UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 359–365

```
358 Захват лямбды — [this, PagePlayer]
360 Если (InstancesMarkedForDiscard.Contains(InInstancePlayer->GetPlaybackInstanceId()))
362   Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Page Transition \"%ls\" has marked instance \"%ls\" for discard but it is still playing in page %d", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *GetInstanceName(), *InInstancePlayer->GetPlaybackInstanceId().ToString(), PagePlayer->PageId)
```

<a id="sym-837602"></a>

## UAvaRundownPageTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 374 · function

```
bool UAvaRundownPageTransition::IsRunning() const
```

AST · строки 374–377

```
376 Возвращает PlayableTransition ? PlayableTransition->IsRunning() : false
```

<a id="sym-837603"></a>

## UAvaRundownPageTransition::HasEnterPagesWithNoTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 379 · function

```
bool UAvaRundownPageTransition::HasEnterPagesWithNoTransitionLogic() const
```

AST · строки 379–400

```
381 Объявляет — const UAvaRundown* Rundown = GetRundown();
382 Если (!Rundown)
384   Возвращает false
387 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : EnterPlayersWeak)
389   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
392     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(Player->PageId);
393     Если (Page.IsValidPage() && !Page.HasTransitionLogic(Rundown))
395       Возвращает true
399 Возвращает false
```

<a id="sym-837604"></a>

## UAvaRundownPageTransition::HasPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 402 · function

```
bool UAvaRundownPageTransition::HasPagePlayer(const UAvaRundownPagePlayer * InPagePlayer) const
```

AST · строки 402–405

```
404 Возвращает EnterPlayersWeak.Contains(InPagePlayer) || PlayingPlayersWeak.Contains(InPagePlayer) || ExitPlayersWeak.Contains(InPagePlayer)
```

<a id="sym-837605"></a>

## UAvaRundownPageTransition::ContainsTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 407 · function

```
bool UAvaRundownPageTransition::ContainsTransitionLayer(const FAvaTagId & InTagId) const
```

Возвращает результат CachedTransitionLayers.Contains с аргументами InTagId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает CachedTransitionLayers.Contains(InTagId)
```

<a id="sym-837606"></a>

## UAvaRundownPageTransition::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 412 · function

```
UAvaRundown * UAvaRundownPageTransition::GetRundown() const
```

AST · строки 412–415

```
414 Возвращает Cast<UAvaRundown>(GetOuter())
```

<a id="sym-837607"></a>

## UAvaRundownPageTransition::FindInstancePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 417 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPageTransition::FindInstancePlayerForPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 417–438

```
419 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition;
420 Если (!InPlayable)
422   Возвращает nullptr
425 Если (UAvaRundownPlaybackInstancePlayer* FoundInstancePlayer = Private::FindInstancePlayerForPlayable(InPlayable, EnterPlayersWeak))
427   Возвращает FoundInstancePlayer
429 Если (UAvaRundownPlaybackInstancePlayer* FoundInstancePlayer = Private::FindInstancePlayerForPlayable(InPlayable, PlayingPlayersWeak))
431   Возвращает FoundInstancePlayer
433 Если (UAvaRundownPlaybackInstancePlayer* FoundInstancePlayer = Private::FindInstancePlayerForPlayable(InPlayable, ExitPlayersWeak))
435   Возвращает FoundInstancePlayer
437 Возвращает nullptr
```

<a id="sym-837608"></a>

## UAvaRundownPageTransition::FindPagePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 440 · function

```
UAvaRundownPagePlayer * UAvaRundownPageTransition::FindPagePlayerForPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 440–456

```
442 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition;
443 Если (UAvaRundownPagePlayer* FoundPagePlayer = Private::FindPagePlayerForPlayable(InPlayable, EnterPlayersWeak))
445   Возвращает FoundPagePlayer
447 Если (UAvaRundownPagePlayer* FoundPagePlayer = Private::FindPagePlayerForPlayable(InPlayable, PlayingPlayersWeak))
449   Возвращает FoundPagePlayer
451 Если (UAvaRundownPagePlayer* FoundPagePlayer = Private::FindPagePlayerForPlayable(InPlayable, ExitPlayersWeak))
453   Возвращает FoundPagePlayer
455 Возвращает nullptr
```

<a id="sym-837609"></a>

## UAvaRundownPageTransition::OnTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 458 · function

```
void UAvaRundownPageTransition::OnTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

AST · строки 458–522

```
460 Объявляет — using namespace UE::AvaPlayback::Utils;
463 Если (InTransition != PlayableTransition || PlayableTransition == nullptr)
465   Завершает вызов без значения
469 Объявляет — UAvaRundownPlaybackInstancePlayer* InstancePlayer = FindInstancePlayerForPlayable(InPlayable);
470 Объявляет — UAvaRundownPagePlayer* PagePlayer = InstancePlayer ? InstancePlayer->GetPagePlayer() : nullptr;
472 Если (InstancePlayer && EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::MarkPlayableDiscard))
474   Вызывает InstancesMarkedForDiscard.Add(InPlayable->GetInstanceId())
476   Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Instance Player Marked for Discard: Id:%ls, Asset:\"%ls\" -> Transition %ls", *GetBriefFrameInfo(), *InstancePlayer->GetPlaybackInstanceId().ToString(), *InstancePlayer->SourceAssetPath.ToString(), *TransitionId.ToString())
480 Если (InstancePlayer && EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::StopPlayable))
483   Если (PlayableTransition->IsEnterPlayable(InPlayable))
485     Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Page Transition \"%ls\" Error: An \"enter\" playable is being discarded for page %d.", *GetBriefFrameInfo(), *GetInstanceName(), (PagePlayer ? PagePlayer->PageId : -1))
490   Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Page Transition \"%ls\" Stopping Instance Player: Id:%ls, Asset:\"%ls\"", *GetBriefFrameInfo(), *GetInstanceName(), *InstancePlayer->GetPlaybackInstanceId().ToString(), *InstancePlayer->SourceAssetPath.ToString())
494   Вызывает InstancePlayer->Stop()
497   Если (PagePlayer && !PagePlayer->IsPlaying())
499     Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Stopping Page Player: PageId:%d", *GetBriefFrameInfo(), PagePlayer->PageId)
502     Вызывает PagePlayer->Stop()
504     Если (UAvaRundown* Rundown = PagePlayer->GetRundown())
506       Вызывает Rundown->RemoveStoppedPagePlayers()
508     Иначе
510       Вызывает UE_LOGF(LogAvaRundown, Error, "Page Transition \"%ls\" failed to remove stopped players: No rundown specified.", *GetInstanceName())
515 Если (EnumHasAnyFlags(InTransitionFlags, EAvaPlayableTransitionEventFlags::Finished))
517   Объявляет — using namespace UE::AvaPlayback::Utils;
518   Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Finishing Page Transition: %ls", *GetBriefFrameInfo(), *GetBriefTransitionDescription())
520   Вызывает Stop()
```

<a id="sym-837610"></a>

## UAvaRundownPageTransition::OnPlayableCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 524 · function

```
void UAvaRundownPageTransition::OnPlayableCreated(UAvaPlaybackGraph * InPlayback,UAvaPlayable * InPlayable)
```

AST · строки 524–530

```
526 Если (UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup())
528   Вызывает PlayableGroup->RegisterVisibilityConstraint(this)
```

<a id="sym-837611"></a>

## UAvaRundownPageTransition::AddPlayersToBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 532 · function

```
void UAvaRundownPageTransition::AddPlayersToBuilder(FAvaPlayableTransitionBuilder & InOutBuilder,const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>> & InPlayersWeak,const TCHAR * InCategory,EAvaPlayableTransitionEntryRole InEntryRole) const
```

AST · строки 532–542

```
535 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPlayersWeak)
537   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
539     Вызывает AddPlayablesToBuilder(InOutBuilder, Player, InCategory, InEntryRole)
```

<a id="sym-837612"></a>

## UAvaRundownPageTransition::AddPlayablesToBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 544 · function

```
void UAvaRundownPageTransition::AddPlayablesToBuilder(FAvaPlayableTransitionBuilder & InOutBuilder,const UAvaRundownPagePlayer * InPlayer,const TCHAR * InCategory,EAvaPlayableTransitionEntryRole InEntryRole) const
```

AST · строки 544–602

```
546 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
548 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InPlayer->InstancePlayers)
550   Объявляет — EAvaPlayableTransitionEntryRole EntryRole = InEntryRole;
553   Если (InstancesBypassingTransition.Contains(InstancePlayer->GetPlaybackInstanceId()))
555     Если (EntryRole != EAvaPlayableTransitionEntryRole::Enter)
557       Переходит к следующей итерации — continue;
561     Записывает в EntryRole значение EAvaPlayableTransitionEntryRole::Playing
564   Если (UAvaPlayable* Playable = GetPlayable(InstancePlayer))
567     Если (EntryRole == EAvaPlayableTransitionEntryRole::Playing)
570       Перебор — for (const FAvaTagHandle& ExitLayer : ExitLayers)
573         Если (ExitLayer.Overlaps(InstancePlayer->TransitionLayer))
575           Записывает в EntryRole значение EAvaPlayableTransitionEntryRole::Exit
576           Выходит из ближайшего цикла или switch — break;
582     Объявляет — const bool bPlayableAdded = InOutBuilder.AddPlayable(Playable, EntryRole);
583     Если (EntryRole == EAvaPlayableTransitionEntryRole::Enter && bPlayableAdded)
585       Вызывает InOutBuilder.AddEnterPlayableValues(GetRemoteControlValues(InPlayer))
588       Если (ReusedInstances.Contains(InstancePlayer->GetPlaybackInstanceId()))
590         Вызывает InOutBuilder.AddPlayable(Playable, EAvaPlayableTransitionEntryRole::Playing, /*bInAllowMultipleAdd*/true)
594   Иначе
597     Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Page Transition \"%ls\" Error: Failed to retrieve \"%ls\" playable for instance {%ls} of page %d.", *UE::AvaPlayback::Utils::GetBriefFrameInfo(), *GetInstanceName(), InCategory, *GetPrettyInstancePlayerInfo(InstancePlayer), InPlayer->PageId)
```

<a id="sym-837613"></a>

## UAvaRundownPageTransition::MakePlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 604 · function

```
void UAvaRundownPageTransition::MakePlayableTransition()
```

AST · строки 604–635

```
606 Объявляет — FAvaPlayableTransitionBuilder TransitionBuilder;
607 Вызывает AddPlayersToBuilder(TransitionBuilder, EnterPlayersWeak, TEXT("Enter"), EAvaPlayableTransitionEntryRole::Enter)
608 Вызывает AddPlayersToBuilder(TransitionBuilder, PlayingPlayersWeak, TEXT("Playing"), EAvaPlayableTransitionEntryRole::Playing)
609 Вызывает AddPlayersToBuilder(TransitionBuilder, ExitPlayersWeak, TEXT("Exit"), EAvaPlayableTransitionEntryRole::Exit)
610 Записывает в PlayableTransition значение TransitionBuilder.MakeTransition(this, TransitionId)
612 Если (PlayableTransition)
614   Объявляет — EAvaPlayableTransitionFlags TransitionFlags = EAvaPlayableTransitionFlags::None;
617   Если (HasEnterPagesWithNoTransitionLogic())
619     Обновляет TransitionFlags операцией |= с EAvaPlayableTransitionFlags::TreatPlayingAsExiting
623   Если (!ReusedInstances.IsEmpty())
625     Обновляет TransitionFlags операцией |= с EAvaPlayableTransitionFlags::HasReusedPlayables
628   Если (bIsPreviewFrameTransition)
630     Обновляет TransitionFlags операцией |= с EAvaPlayableTransitionFlags::PlayEnterPlayablesAtPreviewFrame
633   Вызывает PlayableTransition->SetTransitionFlags(TransitionFlags)
```

<a id="sym-837614"></a>

## UAvaRundownPageTransition::GetInstanceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 637 · function

```
FString UAvaRundownPageTransition::GetInstanceName() const
```

AST · строки 637–644

```
639 Если (const UAvaRundown* Rundown = GetRundown())
641   Возвращает Rundown->GetName() + TEXT(":") + TransitionId.ToString()
643 Возвращает TransitionId.ToString()
```

<a id="sym-837615"></a>

## UAvaRundownPageTransition::LogDetailedTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 646 · function

```
void UAvaRundownPageTransition::LogDetailedTransitionInfo() const
```

AST · строки 646–671

```
648 Если (!UE_LOG_ACTIVE(LogAvaRundown, Verbose))
650   Завершает вызов без значения
653 Объявляет — using namespace UE::AvaPlayback::Utils;
654 Вызывает UE_LOGF(LogAvaRundown, Verbose, "%ls Starting Page Transition \"%ls\":", *GetBriefFrameInfo(), *GetInstanceName())
656 Объявляет — auto LogPlayers = [this](const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>>& InPlayersWeak, const TCHAR* InCategory) { using namespace UE::AvaMedia::Rundown::PageTransition::Private; for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPlayersWeak) { if (const UAvaRundownPagePlayer* Player = PlayerWeak.Get()) { UE_LOGF(LogAvaRundown, Verbose, "- %ls Page: %d, %ls.", InCategory, Player->PageId, *GetPrettyPagePlayerInfo(Player)); } } };
668 Вызывает LogPlayers(EnterPlayersWeak, TEXT("Enter"))
669 Вызывает LogPlayers(PlayingPlayersWeak, TEXT("Playing"))
670 Вызывает LogPlayers(ExitPlayersWeak, TEXT("Exit"))
```

<a id="sym-837616"></a>

## UAvaRundownPageTransition::LogDetailedTransitionInfo::__anon4baf29550602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 657 · function

```
UAvaRundownPageTransition::LogDetailedTransitionInfo::__anon4baf29550602(const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>>& InPlayersWeak, const TCHAR* InCategory)
```

Лямбда AST · строки 657–666

```
656 Захват лямбды — [this]
658 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
659 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPlayersWeak)
661   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
663     Вызывает UE_LOGF(LogAvaRundown, Verbose, "- %ls Page: %d, %ls.", InCategory, Player->PageId, *GetPrettyPagePlayerInfo(Player))
```

<a id="sym-837617"></a>

## UAvaRundownPageTransition::GetBriefTransitionDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 673 · function

```
FString UAvaRundownPageTransition::GetBriefTransitionDescription() const
```

AST · строки 673–693

```
675 Объявляет — auto MakePageIdList = [](const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>>& InPlayersWeak) -> FString { FString PageIdList; for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPlayersWeak) { if (const UAvaRundownPagePlayer* Player = PlayerWeak.Get()) { PageIdList += FString::Printf(TEXT("%s%d"), PageIdList.IsEmpty() ? TEXT("") : TEXT(", "), Player->PageId); } } return PageIdList.IsEmpty() ? TEXT("None") : PageIdList; };
688 Объявляет — const FString EnterPageList = MakePageIdList(EnterPlayersWeak);
689 Объявляет — const FString PlayingPageList = MakePageIdList(PlayingPlayersWeak);
690 Объявляет — const FString ExitPageList = MakePageIdList(ExitPlayersWeak);
691 Возвращает FString::Printf(TEXT("Page Transition \"%s\": Enter Page(s): [%s], Playing Page(s): [%s], Exit Page(s): [%s]."), *GetInstanceName(), *EnterPageList, *PlayingPageList, *ExitPageList)
```

<a id="sym-837618"></a>

## UAvaRundownPageTransition::GetBriefTransitionDescription::__anon4baf29550702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 676 · function

```
FString UAvaRundownPageTransition::GetBriefTransitionDescription::__anon4baf29550702(const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>>& InPlayersWeak)
```

Лямбда AST · строки 676–686

```
675 Захват лямбды — []
677 Объявляет — FString PageIdList;
678 Перебор — for (const TWeakObjectPtr<UAvaRundownPagePlayer>& PlayerWeak : InPlayersWeak)
680   Если (const UAvaRundownPagePlayer* Player = PlayerWeak.Get())
682     Обновляет PageIdList операцией += с FString::Printf(TEXT("%s%d"), PageIdList.IsEmpty() ? TEXT("") : TEXT(", "), Player->PageId)
685 Возвращает PageIdList.IsEmpty() ? TEXT("None") : PageIdList
```

<a id="sym-837619"></a>

## UAvaRundownPageTransition::RegisterToPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 695 · function

```
void UAvaRundownPageTransition::RegisterToPlayableTransitionEvent()
```

AST · строки 695–699

```
697 Вызывает UAvaPlayable::OnTransitionEvent().RemoveAll(this)
698 Вызывает UAvaPlayable::OnTransitionEvent().AddUObject(this, &UAvaRundownPageTransition::OnTransitionEvent)
```

<a id="sym-837620"></a>

## UAvaRundownPageTransition::UnregisterFromPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 701 · function

```
void UAvaRundownPageTransition::UnregisterFromPlayableTransitionEvent() const
```

AST · строки 701–704

```
703 Вызывает UAvaPlayable::OnTransitionEvent().RemoveAll(this)
```

<a id="sym-837621"></a>

## UAvaRundownPageTransition::RegisterEnterPagePlayerEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 706 · function

```
void UAvaRundownPageTransition::RegisterEnterPagePlayerEvents(UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 706–733

```
708 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
710 Если (!InPagePlayer)
712   Завершает вызов без значения
715 Перебор — for (const UAvaRundownPlaybackInstancePlayer* InstancePlayer : InPagePlayer->InstancePlayers)
717   Вызывает CachedTransitionLayers.Add(InstancePlayer->TransitionLayer.TagId)
720   Если (const UAvaPlayable* Playable = GetPlayable(InstancePlayer))
722     Если (UAvaPlayableGroup* PlayableGroup = Playable->GetPlayableGroup())
724       Вызывает PlayableGroup->RegisterVisibilityConstraint(this)
727   Иначе
727     Если (UAvaPlaybackGraph* Playback = GetPlayback(InstancePlayer))
730       Вызывает Playback->OnPlayableCreated.AddUObject(this, &UAvaRundownPageTransition::OnPlayableCreated)
```

<a id="sym-837622"></a>

## UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 735 · function

```
void UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents(UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 735–758

```
737 Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
739 Если (!InPagePlayer)
741   Завершает вызов без значения
744 Вызывает InPagePlayer->ForEachInstancePlayer([this](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { if (UAvaPlaybackGraph* Playback = GetPlayback(InInstancePlayer)) { Playback->OnPlayableCreated.RemoveAll(this); Playback->ForEachPlayable([this](const UAvaPlayable* InPlayable) { if (UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup()) { PlayableGroup->UnregisterVisibilityConstraint(this); } }); } })
```

<a id="sym-837623"></a>

## UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents::__anon4baf29550802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 745 · function

```
UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents::__anon4baf29550802(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 745–757

```
744 Захват лямбды — [this]
746 Если (UAvaPlaybackGraph* Playback = GetPlayback(InInstancePlayer))
748   Вызывает Playback->OnPlayableCreated.RemoveAll(this)
749   Вызывает Playback->ForEachPlayable([this](const UAvaPlayable* InPlayable) { if (UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup()) { PlayableGroup->UnregisterVisibilityConstraint(this); } })
```

<a id="sym-837624"></a>

## UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents::__anon4baf29550802::__anon4baf29550902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 750 · function

```
UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents::__anon4baf29550802::__anon4baf29550902(const UAvaPlayable* InPlayable)
```

Лямбда AST · строки 750–755

```
749 Захват лямбды — [this]
751 Если (UAvaPlayableGroup* PlayableGroup = InPlayable->GetPlayableGroup())
753   Вызывает PlayableGroup->UnregisterVisibilityConstraint(this)
```

<a id="sym-837625"></a>

## UAvaRundownPageTransition::AddPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 760 · function

```
bool UAvaRundownPageTransition::AddPagePlayer(UAvaRundownPagePlayer * InPagePlayer,TArray<TWeakObjectPtr<UAvaRundownPagePlayer>> & OutPagePlayersWeak)
```

AST · строки 760–772

```
762 Если (!InPagePlayer)
764   Возвращает false
767 Вызывает OutPagePlayersWeak.Add(InPagePlayer)
769 Вызывает UpdateChannelName(InPagePlayer)
771 Возвращает true
```

<a id="sym-837626"></a>

## UAvaRundownPageTransition::UpdateChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.cpp, строка 774 · function

```
void UAvaRundownPageTransition::UpdateChannelName(const UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 774–794

```
776 Вызывает check(InPagePlayer)
778 Если (ChannelName.IsNone())
780   Записывает в ChannelName значение InPagePlayer->ChannelFName
782 Иначе
784   Объявляет — using namespace UE::AvaMedia::Rundown::PageTransition::Private;
785   Объявляет — using namespace UE::AvaPlayback::Utils;
788   Если (ChannelName != InPagePlayer->ChannelFName)
790     Вызывает UE_LOGF(LogAvaRundown, Error, "%ls Page Transition \"%ls\": Adding Page: %d, {%ls} in a different channel than previous pages (\"%ls\").", *GetBriefFrameInfo(), *GetInstanceName(), InPagePlayer->PageId, *GetPrettyPagePlayerInfo(InPagePlayer), *ChannelName.ToString())
```

<a id="sym-837627"></a>

## UAvaRundownPageTransition::MakeNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 35 · prototype

```
UAvaRundownPageTransition * UAvaRundownPageTransition::MakeNew(UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0838.md#sym-837589)

<a id="sym-837628"></a>

## UAvaRundownPageTransition::AddEnterPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 37 · prototype

```
bool UAvaRundownPageTransition::AddEnterPage(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837590)

<a id="sym-837629"></a>

## UAvaRundownPageTransition::AddPlayingPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 38 · prototype

```
bool UAvaRundownPageTransition::AddPlayingPage(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837592)

<a id="sym-837630"></a>

## UAvaRundownPageTransition::AddExitPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 39 · prototype

```
bool UAvaRundownPageTransition::AddExitPage(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837593)

<a id="sym-837631"></a>

## UAvaRundownPageTransition::GetEnterPlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 41 · function

```
TConstArrayView<TWeakObjectPtr<UAvaRundownPagePlayer>> UAvaRundownPageTransition::GetEnterPlayers() const
```

AST · строки 41–41

```
41 Возвращает EnterPlayersWeak
```

<a id="sym-837632"></a>

## UAvaRundownPageTransition::GetPlayingPlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 42 · function

```
TConstArrayView<TWeakObjectPtr<UAvaRundownPagePlayer>> UAvaRundownPageTransition::GetPlayingPlayers() const
```

AST · строки 42–42

```
42 Возвращает PlayingPlayersWeak
```

<a id="sym-837633"></a>

## UAvaRundownPageTransition::GetExitPlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 43 · function

```
TConstArrayView<TWeakObjectPtr<UAvaRundownPagePlayer>> UAvaRundownPageTransition::GetExitPlayers() const
```

AST · строки 43–43

```
43 Возвращает ExitPlayersWeak
```

<a id="sym-837634"></a>

## UAvaRundownPageTransition::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 46 · prototype

```
bool UAvaRundownPageTransition::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837594)

Комментарий исходника

```
~ Begin IAvaPlayableVisibilityConstraint
```

<a id="sym-837635"></a>

## UAvaRundownPageTransition::CanStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 50 · prototype

```
bool UAvaRundownPageTransition::CanStart(bool & bOutShouldDiscard)
```

[Разбор связанной реализации](symbols-0838.md#sym-837596)

Комментарий исходника

```
~ Begin UAvaPlaybackTransition
```

<a id="sym-837636"></a>

## UAvaRundownPageTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 51 · prototype

```
void UAvaRundownPageTransition::Start()
```

[Разбор связанной реализации](symbols-0838.md#sym-837597)

<a id="sym-837637"></a>

## UAvaRundownPageTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 52 · prototype

```
void UAvaRundownPageTransition::Stop()
```

[Разбор связанной реализации](symbols-0838.md#sym-837600)

<a id="sym-837638"></a>

## UAvaRundownPageTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 53 · prototype

```
bool UAvaRundownPageTransition::IsRunning() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837602)

<a id="sym-837639"></a>

## UAvaRundownPageTransition::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 57 · function

```
FName UAvaRundownPageTransition::GetChannelName() const
```

AST · строки 57–57

```
57 Возвращает ChannelName
```

<a id="sym-837640"></a>

## UAvaRundownPageTransition::HasEnterPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 59 · function

```
bool UAvaRundownPageTransition::HasEnterPages() const
```

AST · строки 59–59

```
59 Возвращает !EnterPlayersWeak.IsEmpty()
```

<a id="sym-837641"></a>

## UAvaRundownPageTransition::HasEnterPagesWithNoTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 61 · prototype

```
bool UAvaRundownPageTransition::HasEnterPagesWithNoTransitionLogic() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837603)

<a id="sym-837642"></a>

## UAvaRundownPageTransition::HasPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 63 · prototype

```
bool UAvaRundownPageTransition::HasPagePlayer(const UAvaRundownPagePlayer * InPagePlayer) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837604)

<a id="sym-837643"></a>

## UAvaRundownPageTransition::ContainsTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 65 · prototype

```
bool UAvaRundownPageTransition::ContainsTransitionLayer(const FAvaTagId & InTagId) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837605)

<a id="sym-837644"></a>

## UAvaRundownPageTransition::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 67 · prototype

```
UAvaRundown * UAvaRundownPageTransition::GetRundown() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837606)

<a id="sym-837645"></a>

## UAvaRundownPageTransition::GetBriefTransitionDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 69 · prototype

```
FString UAvaRundownPageTransition::GetBriefTransitionDescription() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837617)

<a id="sym-837646"></a>

## UAvaRundownPageTransition::Start_Synchronized

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 90 · prototype

```
void UAvaRundownPageTransition::Start_Synchronized()
```

[Разбор связанной реализации](symbols-0838.md#sym-837599)

Комментарий исходника

```
Implementation of the Start function intended to be synchronized on cluster.
```

<a id="sym-837647"></a>

## UAvaRundownPageTransition::FindInstancePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 92 · prototype

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPageTransition::FindInstancePlayerForPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837607)

<a id="sym-837648"></a>

## UAvaRundownPageTransition::FindPagePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 93 · prototype

```
UAvaRundownPagePlayer * UAvaRundownPageTransition::FindPagePlayerForPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837608)

<a id="sym-837649"></a>

## UAvaRundownPageTransition::OnTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 95 · prototype

```
void UAvaRundownPageTransition::OnTransitionEvent(UAvaPlayable * InPlayable,UAvaPlayableTransition * InTransition,EAvaPlayableTransitionEventFlags InTransitionFlags)
```

[Разбор связанной реализации](symbols-0838.md#sym-837609)

<a id="sym-837650"></a>

## UAvaRundownPageTransition::OnPlayableCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 96 · prototype

```
void UAvaRundownPageTransition::OnPlayableCreated(UAvaPlaybackGraph * InPlayback,UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0838.md#sym-837610)

<a id="sym-837651"></a>

## UAvaRundownPageTransition::AddPlayersToBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 98 · prototype

```
void UAvaRundownPageTransition::AddPlayersToBuilder(FAvaPlayableTransitionBuilder & InOutBuilder,const TArray<TWeakObjectPtr<UAvaRundownPagePlayer>> & InPlayersWeak,const TCHAR * InCategory,EAvaPlayableTransitionEntryRole InEntryRole) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837611)

<a id="sym-837652"></a>

## UAvaRundownPageTransition::AddPlayablesToBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 99 · prototype

```
void UAvaRundownPageTransition::AddPlayablesToBuilder(FAvaPlayableTransitionBuilder & InOutBuilder,const UAvaRundownPagePlayer * InPlayer,const TCHAR * InCategory,EAvaPlayableTransitionEntryRole InEntryRole) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837612)

<a id="sym-837653"></a>

## UAvaRundownPageTransition::MakePlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 101 · prototype

```
void UAvaRundownPageTransition::MakePlayableTransition()
```

[Разбор связанной реализации](symbols-0838.md#sym-837613)

<a id="sym-837654"></a>

## UAvaRundownPageTransition::GetInstanceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 103 · prototype

```
FString UAvaRundownPageTransition::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837614)

<a id="sym-837655"></a>

## UAvaRundownPageTransition::LogDetailedTransitionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 104 · prototype

```
void UAvaRundownPageTransition::LogDetailedTransitionInfo() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837615)

<a id="sym-837656"></a>

## UAvaRundownPageTransition::RegisterToPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 106 · prototype

```
void UAvaRundownPageTransition::RegisterToPlayableTransitionEvent()
```

[Разбор связанной реализации](symbols-0838.md#sym-837619)

<a id="sym-837657"></a>

## UAvaRundownPageTransition::UnregisterFromPlayableTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 107 · prototype

```
void UAvaRundownPageTransition::UnregisterFromPlayableTransitionEvent() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837620)

<a id="sym-837658"></a>

## UAvaRundownPageTransition::RegisterEnterPagePlayerEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 109 · prototype

```
void UAvaRundownPageTransition::RegisterEnterPagePlayerEvents(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837621)

<a id="sym-837659"></a>

## UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 110 · prototype

```
void UAvaRundownPageTransition::UnregisterEnterPagePlayerEvents(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837622)

<a id="sym-837660"></a>

## UAvaRundownPageTransition::AddPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 112 · prototype

```
bool UAvaRundownPageTransition::AddPagePlayer(UAvaRundownPagePlayer * InPagePlayer,TArray<TWeakObjectPtr<UAvaRundownPagePlayer>> & OutPagePlayersWeak)
```

[Разбор связанной реализации](symbols-0838.md#sym-837625)

<a id="sym-837661"></a>

## UAvaRundownPageTransition::UpdateChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransition.h, строка 113 · prototype

```
void UAvaRundownPageTransition::UpdateChannelName(const UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837626)

<a id="sym-837662"></a>

## FAvaRundownPageTransitionBuilder::~FAvaRundownPageTransitionBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.cpp, строка 9 · function

```
FAvaRundownPageTransitionBuilder::~FAvaRundownPageTransitionBuilder()
```

AST · строки 9–41

```
11 Если (Rundown)
13   Перебор — for (UAvaRundownPageTransition* PageTransition : PageTransitions)
16     Перебор — for (UAvaRundownPagePlayer* PagePlayer : Rundown->GetPagePlayers())
18       Если (PagePlayer->ChannelFName == PageTransition->GetChannelName())
20         Если (!PageTransition->HasPagePlayer(PagePlayer))
22           Вызывает PageTransition->AddPlayingPage(PagePlayer)
27     Вызывает Rundown->AddPageTransition(PageTransition)
29     Объявляет — bool bShouldDiscard = false;
30     Если (PageTransition->CanStart(bShouldDiscard))
32       Вызывает PageTransition->Start()
34     Иначе
37       Вызывает Rundown->GetPlaybackManager().PushPlaybackTransitionStartCommand(PageTransition)
```

<a id="sym-837663"></a>

## FAvaRundownPageTransitionBuilder::FindTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.cpp, строка 43 · function

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindTransition(FName InChannelName) const
```

AST · строки 43–53

```
45 Перебор — for (UAvaRundownPageTransition* PageTransition : PageTransitions)
47   Если (PageTransition->GetChannelName() == InChannelName)
49     Возвращает PageTransition
52 Возвращает nullptr
```

<a id="sym-837664"></a>

## FAvaRundownPageTransitionBuilder::FindTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.cpp, строка 55 · function

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindTransition(const UAvaRundownPagePlayer * InPlayer) const
```

AST · строки 55–59

```
58 Возвращает InPlayer ? FindTransition(InPlayer->ChannelFName) : nullptr
```

<a id="sym-837665"></a>

## FAvaRundownPageTransitionBuilder::FindOrAddTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.cpp, строка 61 · function

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindOrAddTransition(FName InChannelName)
```

AST · строки 61–65

```
63 Объявляет — UAvaRundownPageTransition* PageTransition = FindTransition(InChannelName);
64 Возвращает PageTransition ? PageTransition : AddTransition(InChannelName)
```

<a id="sym-837666"></a>

## FAvaRundownPageTransitionBuilder::FindOrAddTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.cpp, строка 67 · function

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindOrAddTransition(const UAvaRundownPagePlayer * InPlayer)
```

AST · строки 67–71

```
69 Объявляет — UAvaRundownPageTransition* PageTransition = FindTransition(InPlayer);
70 Возвращает PageTransition ? PageTransition : AddTransition(InPlayer->ChannelFName)
```

<a id="sym-837667"></a>

## FAvaRundownPageTransitionBuilder::AddTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.cpp, строка 73 · function

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::AddTransition(FName InChannelName)
```

AST · строки 73–82

```
75 Объявляет — UAvaRundownPageTransition* PageTransition = UAvaRundownPageTransition::MakeNew(Rundown);
76 Если (PageTransition)
78   Записывает в PageTransition->ChannelName значение InChannelName
79   Вызывает PageTransitions.Add(PageTransition)
81 Возвращает PageTransition
```

<a id="sym-837668"></a>

## FAvaRundownPageTransitionBuilder::FAvaRundownPageTransitionBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 36 · function

```
FAvaRundownPageTransitionBuilder::FAvaRundownPageTransitionBuilder(UAvaRundown * InRundown)
```

AST · строки 36–36

```
36 Инициализирует — : Rundown(InRundown)
36 Пустое тело функции.
```

<a id="sym-837669"></a>

## FAvaRundownPageTransitionBuilder::~FAvaRundownPageTransitionBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 38 · prototype

```
FAvaRundownPageTransitionBuilder::~FAvaRundownPageTransitionBuilder()
```

[Разбор связанной реализации](symbols-0838.md#sym-837662)

<a id="sym-837670"></a>

## FAvaRundownPageTransitionBuilder::FindTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 45 · prototype

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindTransition(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837663)

Комментарий исходника

```
@brief Finds a suitable page transition object for the channel.
@param InChannel channel we are requesting the transition object for.
@return the requested page transition object or null if not found.
```

<a id="sym-837671"></a>

## FAvaRundownPageTransitionBuilder::FindTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 52 · prototype

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindTransition(const UAvaRundownPagePlayer * InPlayer) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837664)

Комментарий исходника

```
@brief Finds a suitable page transition object for the given page player.
@param InPlayer Page player we are requesting the transition object for.
@return the requested page transition object or null if not found.
```

<a id="sym-837672"></a>

## FAvaRundownPageTransitionBuilder::FindOrAddTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 61 · prototype

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindOrAddTransition(FName InChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837665)

Комментарий исходника

```
@brief Retrieves a suitable page transition object for the given channel.
@param InChannel Channel we are requesting the transition object for.
@return the requested page transition object.

This is where the batching occurs according to criteria.
```

<a id="sym-837673"></a>

## FAvaRundownPageTransitionBuilder::FindOrAddTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 70 · prototype

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::FindOrAddTransition(const UAvaRundownPagePlayer * InPlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837666)

Комментарий исходника

```
@brief Retrieves a suitable page transition object for the given page player.
@param InPlayer Page player we are requesting the transition object for.
@return the requested page transition object.

This is where the batching occurs according to criteria.
```

<a id="sym-837674"></a>

## FAvaRundownPageTransitionBuilder::AddTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Private/Rundown/Transition/AvaRundownPageTransitionBuilder.h, строка 73 · prototype

```
UAvaRundownPageTransition * FAvaRundownPageTransitionBuilder::AddTransition(FName InChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837667)

<a id="sym-837675"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 92 · prototype

```
ENUM_CLASS_FLAGS(EAvaBroadcastChange)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837676"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 103 · prototype

```
ENUM_CLASS_FLAGS(EAvaBroadcastChannelChange)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837677"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 157 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlayableTransitionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837678"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 173 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlayableTransitionEventFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837679"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 188 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlayableRCUpdateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837680"></a>

## FAvaPlaybackChannelParameters::HasAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 213 · function

```
bool FAvaPlaybackChannelParameters::HasAssets() const
```

AST · строки 213–216

```
215 Возвращает !Players.IsEmpty()
```

<a id="sym-837681"></a>

## FAvaPlaybackEventParameters::IsAssetValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 229 · function

```
bool FAvaPlaybackEventParameters::IsAssetValid() const
```

AST · строки 229–232

```
231 Возвращает !Asset.IsNull()
```

<a id="sym-837682"></a>

## FAvaPlaybackEventParameters::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 234 · function

```
const FSoftObjectPath & FAvaPlaybackEventParameters::GetAssetPath() const
```

Возвращает результат Asset.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает Asset.ToSoftObjectPath()
```

<a id="sym-837683"></a>

## FAvaPlaybackEventParameters::RequestTriggerEventAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 239 · function

```
void FAvaPlaybackEventParameters::RequestTriggerEventAction()
```

Выполняет присваивание bTriggerEventAction из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в bTriggerEventAction значение true
```

<a id="sym-837684"></a>

## FAvaPlaybackEventParameters::ShouldTriggerEventAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 244 · function

```
bool FAvaPlaybackEventParameters::ShouldTriggerEventAction() const
```

AST · строки 244–247

```
246 Возвращает bTriggerEventAction
```

<a id="sym-837685"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 268 · prototype

```
ENUM_CLASS_FLAGS(EAvaRundownPageListChange)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837686"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 285 · prototype

```
ENUM_CLASS_FLAGS(EAvaRundownPageChanges)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837687"></a>

## FAvaRundownPageListReference::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 368 · function

```
bool FAvaRundownPageListReference::operator ==(const FAvaRundownPageListReference & InOther) const
```

AST · строки 368–381

```
370 Если (Type != InOther.Type)
372   Возвращает false
375 Если (Type == EAvaRundownPageListType::View && SubListId != InOther.SubListId)
377   Возвращает false
380 Возвращает true
```

<a id="sym-837688"></a>

## FAvaRundownPageListReference::operator !=

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaDefines.h, строка 383 · function

```
bool FAvaRundownPageListReference::operator !=(const FAvaRundownPageListReference & InOther) const
```

AST · строки 383–383

```
383 Возвращает !(*this == InOther)
```

<a id="sym-837689"></a>

## UAvaMediaSettings::UAvaMediaSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 93 · prototype

```
UE_API UAvaMediaSettings::UAvaMediaSettings()
```

[Разбор связанной реализации](symbols-0835.md#sym-834874)

<a id="sym-837690"></a>

## UAvaMediaSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 95 · function

```
const UAvaMediaSettings & UAvaMediaSettings::Get()
```

Границы Ctags · строки 95–95

```
95 Возвращает *GetSingletonInstance()
```

<a id="sym-837691"></a>

## UAvaMediaSettings::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 96 · function

```
UAvaMediaSettings & UAvaMediaSettings::GetMutable()
```

Границы Ctags · строки 96–96

```
96 Возвращает *GetSingletonInstance()
```

<a id="sym-837692"></a>

## UAvaMediaSettings::ToLogVerbosity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 98 · prototype

```
UE_API ELogVerbosity::Type UAvaMediaSettings::ToLogVerbosity(EAvaMediaLogVerbosity InAvaMediaLogVerbosity)
```

[Разбор связанной реализации](symbols-0835.md#sym-834876)

<a id="sym-837693"></a>

## UAvaMediaSettings::GenerateLocalPlaybackServerCommandLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 101 · prototype

```
UE_API FString UAvaMediaSettings::GenerateLocalPlaybackServerCommandLine() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834877)

Комментарий исходника

```
Generates the command line arguments for the local playback server
```

<a id="sym-837694"></a>

## UAvaMediaSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 104 · prototype

```
UE_API void UAvaMediaSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0835.md#sym-834878)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-837695"></a>

## UAvaMediaSettings::PostReloadConfig

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 105 · prototype

```
UE_API void UAvaMediaSettings::PostReloadConfig(FProperty * InPropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-0835.md#sym-834879)

<a id="sym-837696"></a>

## UAvaMediaSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 107 · prototype

```
UE_API void UAvaMediaSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0835.md#sym-834880)

<a id="sym-837697"></a>

## UAvaMediaSettings::GetSingletonInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 259 · prototype

```
UE_API UAvaMediaSettings * UAvaMediaSettings::GetSingletonInstance()
```

[Разбор связанной реализации](symbols-0835.md#sym-834875)

<a id="sym-837698"></a>

## UAvaMediaSettings::UpdateLocalPlaybackServerCommandLinePreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/AvaMediaSettings.h, строка 263 · prototype

```
void UAvaMediaSettings::UpdateLocalPlaybackServerCommandLinePreview()
```

[Разбор связанной реализации](symbols-0835.md#sym-834881)

Комментарий исходника

```
Updates the command line preview to reflect the latest local playback server settings
```

<a id="sym-837699"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAvaBroadcastChanged,EAvaBroadcastChange)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaBroadcastChanged,EAvaBroadcastChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837700"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaBroadcast,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-837701"></a>

## UAvaBroadcast::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 29 · prototype

```
UAvaBroadcast & UAvaBroadcast::Get()
```

[Разбор связанной реализации](symbols-0835.md#sym-834891)

<a id="sym-837702"></a>

## UAvaBroadcast::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 31 · prototype

```
void UAvaBroadcast::BeginDestroy()
```

[Разбор связанной реализации](symbols-0835.md#sym-834892)

<a id="sym-837703"></a>

## UAvaBroadcast::GetBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 34 · prototype

```
UAvaBroadcast * UAvaBroadcast::GetBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834893)

<a id="sym-837704"></a>

## UAvaBroadcast::StartBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 37 · prototype

```
void UAvaBroadcast::StartBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834894)

<a id="sym-837705"></a>

## UAvaBroadcast::StopBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 40 · prototype

```
void UAvaBroadcast::StopBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834895)

<a id="sym-837706"></a>

## UAvaBroadcast::IsBroadcastingAnyChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 43 · prototype

```
bool UAvaBroadcast::IsBroadcastingAnyChannel() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834896)

<a id="sym-837707"></a>

## UAvaBroadcast::IsBroadcastingAllChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 46 · prototype

```
bool UAvaBroadcast::IsBroadcastingAllChannels() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834897)

<a id="sym-837708"></a>

## UAvaBroadcast::ConditionalStartBroadcastChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 53 · prototype

```
bool UAvaBroadcast::ConditionalStartBroadcastChannel(const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834898)

Комментарий исходника

```
@brief Starts the channel if not started. Does nothing if already started.
@param InChannelName Name of the channel to conditionally start.
@return true if the channel is started (including if it was already started), false if the channel couldn't be started.
```

<a id="sym-837709"></a>

## UAvaBroadcast::GetProfileNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 55 · prototype

```
TArray<FName> UAvaBroadcast::GetProfileNames() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834899)

<a id="sym-837710"></a>

## UAvaBroadcast::GetProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 57 · prototype

```
const TMap<FName,FAvaBroadcastProfile> & UAvaBroadcast::GetProfiles() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834900)

<a id="sym-837711"></a>

## UAvaBroadcast::CreateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 60 · prototype

```
FName UAvaBroadcast::CreateProfile(FName InProfileName,bool bMakeCurrentProfile=true)
```

[Разбор связанной реализации](symbols-0835.md#sym-834901)

Комментарий исходника

```
Returns the actual name of the profile created. Defers in Number from InProfileName if it is an already existing Profile
```

<a id="sym-837712"></a>

## UAvaBroadcast::DuplicateProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 62 · prototype

```
bool UAvaBroadcast::DuplicateProfile(FName InNewProfile,FName InTemplateProfile,bool bMakeCurrentProfile=true)
```

[Разбор связанной реализации](symbols-0835.md#sym-834902)

<a id="sym-837713"></a>

## UAvaBroadcast::DuplicateCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 64 · prototype

```
bool UAvaBroadcast::DuplicateCurrentProfile(FName InNewProfileName=NAME_None,bool bMakeCurrentProfile=true)
```

[Разбор связанной реализации](symbols-0835.md#sym-834903)

<a id="sym-837714"></a>

## UAvaBroadcast::RemoveProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 66 · prototype

```
bool UAvaBroadcast::RemoveProfile(FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834904)

<a id="sym-837715"></a>

## UAvaBroadcast::CanRenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 68 · prototype

```
bool UAvaBroadcast::CanRenameProfile(FName InProfileName,FName InNewProfileName,FText * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834905)

<a id="sym-837716"></a>

## UAvaBroadcast::RenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 70 · prototype

```
bool UAvaBroadcast::RenameProfile(FName InProfileName,FName InNewProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834906)

<a id="sym-837717"></a>

## UAvaBroadcast::SetCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 72 · prototype

```
bool UAvaBroadcast::SetCurrentProfile(FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834907)

<a id="sym-837718"></a>

## UAvaBroadcast::GetCurrentProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 74 · function

```
FName UAvaBroadcast::GetCurrentProfileName() const
```

AST · строки 74–74

```
74 Возвращает CurrentProfile
```

<a id="sym-837719"></a>

## UAvaBroadcast::GetProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 76 · prototype

```
FAvaBroadcastProfile & UAvaBroadcast::GetProfile(FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834908)

<a id="sym-837720"></a>

## UAvaBroadcast::GetProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 78 · prototype

```
const FAvaBroadcastProfile & UAvaBroadcast::GetProfile(FName InProfileName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834909)

<a id="sym-837721"></a>

## UAvaBroadcast::GetCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 80 · function

```
FAvaBroadcastProfile & UAvaBroadcast::GetCurrentProfile()
```

Возвращает результат GetProfile с аргументами CurrentProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает GetProfile(CurrentProfile)
```

<a id="sym-837722"></a>

## UAvaBroadcast::GetCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 82 · function

```
const FAvaBroadcastProfile & UAvaBroadcast::GetCurrentProfile() const
```

Возвращает результат GetProfile с аргументами CurrentProfile. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает GetProfile(CurrentProfile)
```

<a id="sym-837723"></a>

## UAvaBroadcast::LoadBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 84 · prototype

```
void UAvaBroadcast::LoadBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834910)

<a id="sym-837724"></a>

## UAvaBroadcast::SaveBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 85 · prototype

```
void UAvaBroadcast::SaveBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834911)

<a id="sym-837725"></a>

## UAvaBroadcast::GetBroadcastSaveFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 86 · prototype

```
FString UAvaBroadcast::GetBroadcastSaveFilepath() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834912)

<a id="sym-837726"></a>

## UAvaBroadcast::QueueNotifyChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 89 · prototype

```
void UAvaBroadcast::QueueNotifyChange(EAvaBroadcastChange InChange)
```

[Разбор связанной реализации](symbols-0835.md#sym-834913)

Комментарий исходника

```
Rather than Immediately calling the Broadcast Event change, it will queue all the multiple calls and dispatch it once to avoid redundancy
```

<a id="sym-837727"></a>

## UAvaBroadcast::AddChangeListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 91 · prototype

```
FDelegateHandle UAvaBroadcast::AddChangeListener(FOnAvaBroadcastChanged::FDelegate && InDelegate)
```

[Разбор связанной реализации](symbols-0835.md#sym-834915)

<a id="sym-837728"></a>

## UAvaBroadcast::RemoveChangeListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 92 · prototype

```
void UAvaBroadcast::RemoveChangeListener(FDelegateHandle InDelegateHandle)
```

[Разбор связанной реализации](symbols-0835.md#sym-834916)

<a id="sym-837729"></a>

## UAvaBroadcast::RemoveChangeListener

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 93 · prototype

```
void UAvaBroadcast::RemoveChangeListener(FDelegateUserObjectConst InUserObject)
```

[Разбор связанной реализации](symbols-0835.md#sym-834917)

<a id="sym-837730"></a>

## UAvaBroadcast::GetChannelNameCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 96 · prototype

```
int32 UAvaBroadcast::GetChannelNameCount() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834918)

<a id="sym-837731"></a>

## UAvaBroadcast::GetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 102 · prototype

```
int32 UAvaBroadcast::GetChannelIndex(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834919)

Комментарий исходника

```
Returns the index of the channel in the channel name array.
Remark: don't use this index to lookup in a profile's channel array.
```

<a id="sym-837732"></a>

## UAvaBroadcast::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 104 · prototype

```
FName UAvaBroadcast::GetChannelName(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834920)

<a id="sym-837733"></a>

## UAvaBroadcast::GetOrAddChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 105 · prototype

```
FName UAvaBroadcast::GetOrAddChannelName(int32 ChannelIndex)
```

[Разбор связанной реализации](symbols-0835.md#sym-834921)

<a id="sym-837734"></a>

## UAvaBroadcast::AddChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 112 · prototype

```
int32 UAvaBroadcast::AddChannelName(FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834922)

Комментарий исходника

```
Add the given channel name to the array of channel names.
The channel name must be unique, if it already exists, the existing index is returned instead.
@return the index in the array where the name was added.
```

<a id="sym-837735"></a>

## UAvaBroadcast::UpdateChannelNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 114 · prototype

```
void UAvaBroadcast::UpdateChannelNames()
```

[Разбор связанной реализации](symbols-0835.md#sym-834924)

<a id="sym-837736"></a>

## UAvaBroadcast::CanRenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 116 · prototype

```
bool UAvaBroadcast::CanRenameChannel(FName InChannelName,FName InNewChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834925)

<a id="sym-837737"></a>

## UAvaBroadcast::CanRenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 117 · prototype

```
bool UAvaBroadcast::CanRenameChannel(FName InChannelName,FName InNewChannelName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834926)

<a id="sym-837738"></a>

## UAvaBroadcast::RenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 119 · prototype

```
bool UAvaBroadcast::RenameChannel(FName InChannelName,FName InNewChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834927)

<a id="sym-837739"></a>

## UAvaBroadcast::RenameChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 120 · prototype

```
bool UAvaBroadcast::RenameChannel(FName InChannelName,FName InNewChannelName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0835.md#sym-834928)

<a id="sym-837740"></a>

## UAvaBroadcast::SetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 126 · prototype

```
void UAvaBroadcast::SetChannelType(FName InChannelName,EAvaBroadcastChannelType InChannelType)
```

[Разбор связанной реализации](symbols-0835.md#sym-834929)

Комментарий исходника

```
Sets the type (ex: Program or Preview) of the given channel across all profiles.
Channel type for a given channel is the same in all profiles.
```

<a id="sym-837741"></a>

## UAvaBroadcast::GetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 128 · prototype

```
EAvaBroadcastChannelType UAvaBroadcast::GetChannelType(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834930)

<a id="sym-837742"></a>

## UAvaBroadcast::PinChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 133 · prototype

```
void UAvaBroadcast::PinChannel(FName InChannelName,FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834931)

Комментарий исходника

```
Pins the given channel from the given profile to persist across all the profiles.
```

<a id="sym-837743"></a>

## UAvaBroadcast::UnpinChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 138 · prototype

```
void UAvaBroadcast::UnpinChannel(FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834932)

Комментарий исходника

```
Unpins the given channel (if it was pinned) so that is no longer persists across all profiles.
```

<a id="sym-837744"></a>

## UAvaBroadcast::IsChannelPinned

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 140 · function

```
bool UAvaBroadcast::IsChannelPinned(FName InChannelName) const
```

Возвращает результат PinnedChannels.Contains с аргументами InChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает PinnedChannels.Contains(InChannelName)
```

<a id="sym-837745"></a>

## UAvaBroadcast::GetPinnedChannelProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 145 · prototype

```
FName UAvaBroadcast::GetPinnedChannelProfileName(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834933)

Комментарий исходника

```
If the given channel was pinned, returns the profile it was pinned in, returns Name_None otherwise.
```

<a id="sym-837746"></a>

## UAvaBroadcast::RebuildProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 152 · prototype

```
void UAvaBroadcast::RebuildProfiles()
```

[Разбор связанной реализации](symbols-0835.md#sym-834934)

Комментарий исходника

```
Rebuilds the channel lists that might include pinned channels from other profiles.
This is necessary for functions such as GetChannels().
@remark This relies on the channel names being updated (UpdateChannelNames) prior to this call.
```

<a id="sym-837747"></a>

## UAvaBroadcast::GetOnChannelsListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 154 · function

```
FOnAvaBroadcastChannelsListChanged & UAvaBroadcast::GetOnChannelsListChanged()
```

Границы Ctags · строки 154–154

```
154 Возвращает OnChannelsListChanged
```

<a id="sym-837748"></a>

## UAvaBroadcast::SetCanShowPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 166 · function

```
void UAvaBroadcast::SetCanShowPreview(bool bInCanShowPreview)
```

Выполняет присваивание bCanShowPreview из bInCanShowPreview. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–166

```
166 Записывает в bCanShowPreview значение bInCanShowPreview
```

<a id="sym-837749"></a>

## UAvaBroadcast::CanShowPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 167 · function

```
bool UAvaBroadcast::CanShowPreview() const
```

AST · строки 167–167

```
167 Возвращает bCanShowPreview
```

<a id="sym-837750"></a>

## UAvaBroadcast::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 168 · prototype

```
void UAvaBroadcast::PostEditUndo()
```

[Разбор связанной реализации](symbols-0835.md#sym-834935)

<a id="sym-837751"></a>

## UAvaBroadcast::CreateProfileInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 173 · prototype

```
FAvaBroadcastProfile & UAvaBroadcast::CreateProfileInternal(FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834936)

<a id="sym-837752"></a>

## UAvaBroadcast::EnsureValidCurrentProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 175 · prototype

```
void UAvaBroadcast::EnsureValidCurrentProfile()
```

[Разбор связанной реализации](symbols-0835.md#sym-834937)

<a id="sym-837753"></a>

## UAvaBroadcast::UpdateProfileNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 176 · prototype

```
void UAvaBroadcast::UpdateProfileNames()
```

[Разбор связанной реализации](symbols-0835.md#sym-834938)

<a id="sym-837754"></a>

## UAvaBroadcast::BuildChannelIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcast.h, строка 177 · prototype

```
TArray<int32> UAvaBroadcast::BuildChannelIndices() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834923)

<a id="sym-837755"></a>

## UAvaBroadcastLibrary::GetChannelViewportSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastLibrary.h, строка 17 · prototype

```
FVector2D UAvaBroadcastLibrary::GetChannelViewportSize(const UObject * InWorldContextObject)
```

[Разбор связанной реализации](symbols-0835.md#sym-834951)

Комментарий исходника

```
Returns the current channel's viewport size.
```

<a id="sym-837756"></a>

## UAvaBroadcastLibrary::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastLibrary.h, строка 21 · prototype

```
FName UAvaBroadcastLibrary::GetChannelName(const UObject * InWorldContextObject)
```

[Разбор связанной реализации](symbols-0835.md#sym-834952)

Комментарий исходника

```
Returns the current channel's name. Will return "None" if not running as part of the broadcast framework.
```

<a id="sym-837757"></a>

## UAvaBroadcastLibrary::GetChannelStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastLibrary.h, строка 25 · prototype

```
EAvaBroadcastChannelState UAvaBroadcastLibrary::GetChannelStatus(const FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834953)

Комментарий исходника

```
Returns the channel status.
```

<a id="sym-837758"></a>

## UAvaBroadcastLibrary::GetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastLibrary.h, строка 29 · prototype

```
EAvaBroadcastChannelType UAvaBroadcastLibrary::GetChannelType(const FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834954)

Комментарий исходника

```
Returns the channel type.
```

<a id="sym-837759"></a>

## FAvaBroadcastProfile::GetNullProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 18 · prototype

```
FAvaBroadcastProfile & FAvaBroadcastProfile::GetNullProfile()
```

[Разбор связанной реализации](symbols-0835.md#sym-834955)

<a id="sym-837760"></a>

## FAvaBroadcastProfile::FAvaBroadcastProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 19 · function

```
FAvaBroadcastProfile::FAvaBroadcastProfile()
```

AST · строки 19–19

```
19 Инициализирует — : FAvaBroadcastProfile(nullptr, NAME_None)
19 Пустое тело функции.
```

<a id="sym-837761"></a>

## FAvaBroadcastProfile::FAvaBroadcastProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 20 · prototype

```
FAvaBroadcastProfile::FAvaBroadcastProfile(UAvaBroadcast * InBroadcast,FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834956)

<a id="sym-837762"></a>

## FAvaBroadcastProfile::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 22 · prototype

```
void FAvaBroadcastProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-0835.md#sym-834957)

<a id="sym-837763"></a>

## FAvaBroadcastProfile::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 24 · function

```
FName FAvaBroadcastProfile::GetName() const
```

AST · строки 24–24

```
24 Возвращает ProfileName
```

<a id="sym-837764"></a>

## FAvaBroadcastProfile::GetBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 25 · prototype

```
UAvaBroadcast & FAvaBroadcastProfile::GetBroadcast() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834958)

<a id="sym-837765"></a>

## FAvaBroadcastProfile::SetProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 27 · prototype

```
void FAvaBroadcastProfile::SetProfileName(FName InProfileName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834959)

<a id="sym-837766"></a>

## FAvaBroadcastProfile::CopyProfiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 29 · prototype

```
void FAvaBroadcastProfile::CopyProfiles(const FAvaBroadcastProfile & InSourceProfile,FAvaBroadcastProfile & OutTargetProfile)
```

[Разбор связанной реализации](symbols-0835.md#sym-834960)

<a id="sym-837767"></a>

## FAvaBroadcastProfile::StartChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 31 · prototype

```
bool FAvaBroadcastProfile::StartChannelBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834961)

<a id="sym-837768"></a>

## FAvaBroadcastProfile::StopChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 32 · prototype

```
void FAvaBroadcastProfile::StopChannelBroadcast()
```

[Разбор связанной реализации](symbols-0835.md#sym-834962)

<a id="sym-837769"></a>

## FAvaBroadcastProfile::IsBroadcastingAnyChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 34 · prototype

```
bool FAvaBroadcastProfile::IsBroadcastingAnyChannel() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834963)

<a id="sym-837770"></a>

## FAvaBroadcastProfile::IsBroadcastingAllChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 35 · prototype

```
bool FAvaBroadcastProfile::IsBroadcastingAllChannels() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834964)

<a id="sym-837771"></a>

## FAvaBroadcastProfile::IsValidProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 37 · prototype

```
bool FAvaBroadcastProfile::IsValidProfile() const
```

[Разбор связанной реализации](symbols-0835.md#sym-834965)

<a id="sym-837772"></a>

## FAvaBroadcastProfile::PostLoadProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 39 · prototype

```
void FAvaBroadcastProfile::PostLoadProfile(bool bInIsProfileActive,UAvaBroadcast * InParentBroadcast)
```

[Разбор связанной реализации](symbols-0835.md#sym-834967)

<a id="sym-837773"></a>

## FAvaBroadcastProfile::UpdateChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 41 · prototype

```
void FAvaBroadcastProfile::UpdateChannels(bool bInIsProfileActive)
```

[Разбор связанной реализации](symbols-0835.md#sym-834968)

<a id="sym-837774"></a>

## FAvaBroadcastProfile::AddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 46 · prototype

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::AddChannel(FName InChannelName=NAME_None)
```

[Разбор связанной реализации](symbols-0835.md#sym-834970)

Комментарий исходника

```
Add a channel with the given name. If NAME_None, a default name is given to the channel.
```

<a id="sym-837775"></a>

## FAvaBroadcastProfile::RemoveChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 53 · prototype

```
bool FAvaBroadcastProfile::RemoveChannel(FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834971)

Комментарий исходника

```
@brief Removes the channel with given name.
@param InChannelName Name of the channel to remove.
@return true if the channel was removed, false otherwise.
```

<a id="sym-837776"></a>

## FAvaBroadcastProfile::GetChannelIndexInProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 61 · prototype

```
int32 FAvaBroadcastProfile::GetChannelIndexInProfile(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834974)

Комментарий исходника

```
Finds the corresponding index of the channel with the given name in the current
array of channels (including pinned channels) for this profile.
@remark This index can be used to lookup directly in the profile's channel array.
@return INDEX_NONE if not found.
```

<a id="sym-837777"></a>

## FAvaBroadcastProfile::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 70 · prototype

```
const FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetChannel(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834978)

Комментарий исходника

```
@brief Finds the channel (including pinned channels) with the given name.
@remark	Pinned channels have priority, i.e. if the profile defines a local
		channel of the given name, it will be overriden by the pinned channel. 
@param InChannelName Name of the channel to find.
@return reference to requested channel or invalid channel if not found.
```

<a id="sym-837778"></a>

## FAvaBroadcastProfile::GetChannelMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 79 · prototype

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetChannelMutable(FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834979)

Комментарий исходника

```
@brief Finds the channel (including pinned channels) with the given name.
@remark	Pinned channels have priority, i.e. if the profile defines a local
		channel of the given name, it will be overriden by the pinned channel. 
@param InChannelName Name of the channel to find.
@return reference to requested channel or invalid channel if not found.
```

<a id="sym-837779"></a>

## FAvaBroadcastProfile::GetOrAddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 86 · prototype

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetOrAddChannel(FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834980)

Комментарий исходника

```
@brief Finds the existing channel with given name, or create it if missing.
@param InChannelName Name of the channel to find or create.
@return Reference to the requested or created channel.
```

<a id="sym-837780"></a>

## FAvaBroadcastProfile::GetChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 88 · function

```
const TArray<FAvaBroadcastOutputChannel * > & FAvaBroadcastProfile::GetChannels() const
```

Границы Ctags · строки 88–88

```
88 Возвращает ResolvedChannels
```

<a id="sym-837781"></a>

## FAvaBroadcastProfile::GetChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 89 · function

```
TArray<FAvaBroadcastOutputChannel * > & FAvaBroadcastProfile::GetChannels()
```

Границы Ctags · строки 89–89

```
89 Возвращает ResolvedChannels
```

<a id="sym-837782"></a>

## FAvaBroadcastProfile::AddChannelMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 91 · prototype

```
UMediaOutput * FAvaBroadcastProfile::AddChannelMediaOutput(FName InChannelName,const UClass * InMediaOutputClass,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0835.md#sym-834981)

<a id="sym-837783"></a>

## FAvaBroadcastProfile::RemoveChannelMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 92 · prototype

```
int32 FAvaBroadcastProfile::RemoveChannelMediaOutputs(FName InChannelName,const TArray<UMediaOutput * > & InMediaOutputs)
```

[Разбор связанной реализации](symbols-0835.md#sym-834982)

<a id="sym-837784"></a>

## FAvaBroadcastProfile::GetLocalChannelIndexInProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 101 · prototype

```
int32 FAvaBroadcastProfile::GetLocalChannelIndexInProfile(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834972)

Комментарий исходника

```
Finds the corresponding index of the channel with the given name in the current
array of local channels (not including pinned channels) for this profile.
@remark This index can be used to lookup directly in the profile's channel array.
@return INDEX_NONE if not found.
```

<a id="sym-837785"></a>

## FAvaBroadcastProfile::GetLocalChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 108 · prototype

```
const FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetLocalChannel(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0835.md#sym-834976)

Комментарий исходника

```
@brief Finds the local channel (not including pinned channels) with the given name.
@param InChannelName Name of the channel to find.
@return reference to requested channel or invalid channel if not found.
```

<a id="sym-837786"></a>

## FAvaBroadcastProfile::GetLocalChannelMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 115 · prototype

```
FAvaBroadcastOutputChannel & FAvaBroadcastProfile::GetLocalChannelMutable(FName InChannelName)
```

[Разбор связанной реализации](symbols-0835.md#sym-834977)

Комментарий исходника

```
@brief Finds the local channel (not including pinned channels) with the given name.
@param InChannelName Name of the channel to find.
@return reference to requested channel or invalid channel if not found.
```

<a id="sym-837787"></a>

## FAvaBroadcastProfile::GetLocalChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 117 · function

```
const TArray<FAvaBroadcastOutputChannel> & FAvaBroadcastProfile::GetLocalChannels() const
```

Границы Ctags · строки 117–117

```
117 Возвращает Channels
```

<a id="sym-837788"></a>

## FAvaBroadcastProfile::GetLocalChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 118 · function

```
TArray<FAvaBroadcastOutputChannel> & FAvaBroadcastProfile::GetLocalChannels()
```

Границы Ctags · строки 118–118

```
118 Возвращает Channels
```

<a id="sym-837789"></a>

## FAvaBroadcastProfile::ResolveChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/AvaBroadcastProfile.h, строка 121 · prototype

```
void FAvaBroadcastProfile::ResolveChannels()
```

[Разбор связанной реализации](symbols-0835.md#sym-834969)

Комментарий исходника

```
Resolve pinned channels.
```

<a id="sym-837790"></a>

## FAvaBroadcastMediaOutputInfo::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastMediaOutputInfo.h, строка 48 · function

```
bool FAvaBroadcastMediaOutputInfo::IsValid() const
```

AST · строки 48–51

```
50 Возвращает !DeviceName.IsNone()
```

<a id="sym-837791"></a>

## FAvaBroadcastMediaOutputInfo::IsRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastMediaOutputInfo.h, строка 53 · function

```
bool FAvaBroadcastMediaOutputInfo::IsRemote() const
```

Возвращает результат IsRemote с аргументами ServerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает IsRemote(ServerName)
```

<a id="sym-837792"></a>

## FAvaBroadcastMediaOutputInfo::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastMediaOutputInfo.h, строка 55 · prototype

```
void FAvaBroadcastMediaOutputInfo::PostLoad()
```

[Разбор связанной реализации](symbols-0836.md#sym-835002)

<a id="sym-837793"></a>

## FAvaBroadcastMediaOutputInfo::IsRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastMediaOutputInfo.h, строка 58 · prototype

```
bool FAvaBroadcastMediaOutputInfo::IsRemote(const FString & InServerName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835001)

Комментарий исходника

```
Determines if the given server name is considered "remote", i.e. from a different instance.
```

<a id="sym-837794"></a>

## FAvaBroadcastCapture::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 50 · prototype

```
FAvaBroadcastCapture::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMediaCaptureStateChanged,const UMediaCapture * InMediaCapture,const UMediaOutput * InMediaOutput)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaCaptureStateChanged,const UMediaCapture * InMediaCapture,const UMediaOutput * InMediaOutput). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-837795"></a>

## FAvaBroadcastCapture::FAvaBroadcastCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 53 · prototype

```
FAvaBroadcastCapture::FAvaBroadcastCapture()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837796"></a>

## FAvaBroadcastCapture::~FAvaBroadcastCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 54 · function

```
FAvaBroadcastCapture::~FAvaBroadcastCapture()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Reset()
```

<a id="sym-837797"></a>

## FAvaBroadcastCapture::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 59 · prototype

```
void FAvaBroadcastCapture::Reset(UMediaCapture * InMediaCapture=nullptr,UMediaOutput * InMediaOutput=nullptr,UTextureRenderTarget2D * InRenderTarget=nullptr)
```

[Разбор связанной реализации](symbols-0836.md#sym-835004)

<a id="sym-837798"></a>

## FAvaBroadcastCapture::OnStateChangedNative

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 63 · prototype

```
void FAvaBroadcastCapture::OnStateChangedNative()
```

[Разбор связанной реализации](symbols-0836.md#sym-835005)

Комментарий исходника

```
Handler for MediaCapture's OnStateChangedNative event.
```

<a id="sym-837799"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 72 · prototype

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837800"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 73 · prototype

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel(ENoInit NoInit)
```

[Разбор связанной реализации](symbols-0836.md#sym-835006)

<a id="sym-837801"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 76 · prototype

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel(FAvaBroadcastProfile * InProfile)
```

[Разбор связанной реализации](symbols-0836.md#sym-835007)

<a id="sym-837802"></a>

## FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 78 · prototype

```
FAvaBroadcastOutputChannel::FAvaBroadcastOutputChannel(FName InProfileName,UAvaBroadcast * InBroadcast)
```

[Разбор связанной реализации](symbols-0836.md#sym-835008)

<a id="sym-837803"></a>

## FAvaBroadcastOutputChannel::~FAvaBroadcastOutputChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 79 · prototype

```
FAvaBroadcastOutputChannel::~FAvaBroadcastOutputChannel()
```

[Разбор связанной реализации](symbols-0836.md#sym-835015)

<a id="sym-837804"></a>

## FAvaBroadcastOutputChannel::ReleasePlaceholderResources

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 81 · prototype

```
void FAvaBroadcastOutputChannel::ReleasePlaceholderResources()
```

[Разбор связанной реализации](symbols-0836.md#sym-835016)

<a id="sym-837805"></a>

## FAvaBroadcastOutputChannel::ReleasePlaceholderRenderTargets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 82 · prototype

```
void FAvaBroadcastOutputChannel::ReleasePlaceholderRenderTargets()
```

[Разбор связанной реализации](symbols-0836.md#sym-835017)

<a id="sym-837806"></a>

## FAvaBroadcastOutputChannel::ReleaseOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 83 · prototype

```
void FAvaBroadcastOutputChannel::ReleaseOutputs()
```

[Разбор связанной реализации](symbols-0836.md#sym-835018)

<a id="sym-837807"></a>

## FAvaBroadcastOutputChannel::GetNullChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 85 · prototype

```
FAvaBroadcastOutputChannel & FAvaBroadcastOutputChannel::GetNullChannel()
```

[Разбор связанной реализации](symbols-0836.md#sym-835014)

<a id="sym-837808"></a>

## FAvaBroadcastOutputChannel::DuplicateChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 87 · prototype

```
void FAvaBroadcastOutputChannel::DuplicateChannel(const FAvaBroadcastOutputChannel & InSourceChannel,FAvaBroadcastOutputChannel & OutTargetChannel)
```

[Разбор связанной реализации](symbols-0836.md#sym-835019)

<a id="sym-837809"></a>

## FAvaBroadcastOutputChannel::SetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 93 · prototype

```
void FAvaBroadcastOutputChannel::SetChannelIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0836.md#sym-835020)

Комментарий исходника

```
Set this channel's index in the broadcast's channel names array.
Remark: don't use this index to lookup directly in the profile's channel array.
```

<a id="sym-837810"></a>

## FAvaBroadcastOutputChannel::GetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 99 · function

```
int32 FAvaBroadcastOutputChannel::GetChannelIndex() const
```

AST · строки 99–99

```
99 Возвращает ChannelIndex
```

<a id="sym-837811"></a>

## FAvaBroadcastOutputChannel::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 101 · prototype

```
FName FAvaBroadcastOutputChannel::GetChannelName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835021)

<a id="sym-837812"></a>

## FAvaBroadcastOutputChannel::GetChannelType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 103 · prototype

```
EAvaBroadcastChannelType FAvaBroadcastOutputChannel::GetChannelType() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835022)

<a id="sym-837813"></a>

## FAvaBroadcastOutputChannel::GetProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 105 · prototype

```
FName FAvaBroadcastOutputChannel::GetProfileName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835023)

<a id="sym-837814"></a>

## FAvaBroadcastOutputChannel::GetProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 107 · prototype

```
FAvaBroadcastProfile & FAvaBroadcastOutputChannel::GetProfile() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835024)

<a id="sym-837815"></a>

## FAvaBroadcastOutputChannel::RefreshState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 109 · prototype

```
EAvaBroadcastChannelState FAvaBroadcastOutputChannel::RefreshState()
```

[Разбор связанной реализации](symbols-0836.md#sym-835025)

<a id="sym-837816"></a>

## FAvaBroadcastOutputChannel::GetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 111 · function

```
EAvaBroadcastChannelState FAvaBroadcastOutputChannel::GetState() const
```

AST · строки 111–111

```
111 Возвращает ChannelState
```

<a id="sym-837817"></a>

## FAvaBroadcastOutputChannel::GetIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 112 · function

```
EAvaBroadcastIssueSeverity FAvaBroadcastOutputChannel::GetIssueSeverity() const
```

AST · строки 112–112

```
112 Возвращает ChannelIssueSeverity
```

<a id="sym-837818"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 114 · prototype

```
EAvaBroadcastIssueSeverity FAvaBroadcastOutputChannel::GetMediaOutputIssueSeverity(EAvaBroadcastOutputState InOutputState,const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835026)

<a id="sym-837819"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputIssueMessages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 115 · prototype

```
const TArray<FString> & FAvaBroadcastOutputChannel::GetMediaOutputIssueMessages(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835027)

<a id="sym-837820"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 116 · prototype

```
EAvaBroadcastOutputState FAvaBroadcastOutputChannel::GetMediaOutputState(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835028)

<a id="sym-837821"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 117 · prototype

```
const FAvaBroadcastMediaOutputInfo & FAvaBroadcastOutputChannel::GetMediaOutputInfo(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835029)

<a id="sym-837822"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputInfoMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 118 · prototype

```
FAvaBroadcastMediaOutputInfo * FAvaBroadcastOutputChannel::GetMediaOutputInfoMutable(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835030)

<a id="sym-837823"></a>

## FAvaBroadcastOutputChannel::IsEditingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 120 · prototype

```
bool FAvaBroadcastOutputChannel::IsEditingEnabled() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835032)

<a id="sym-837824"></a>

## FAvaBroadcastOutputChannel::SetState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 123 · prototype

```
void FAvaBroadcastOutputChannel::SetState(EAvaBroadcastChannelState InState,EAvaBroadcastIssueSeverity InIssueSeverity)
```

[Разбор связанной реализации](symbols-0836.md#sym-835033)

<a id="sym-837825"></a>

## FAvaBroadcastOutputChannel::UpdatePlaceholder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 125 · prototype

```
void FAvaBroadcastOutputChannel::UpdatePlaceholder()
```

[Разбор связанной реализации](symbols-0836.md#sym-835034)

<a id="sym-837826"></a>

## FAvaBroadcastOutputChannel::UpdatePlaceholderRenderTargets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 126 · prototype

```
void FAvaBroadcastOutputChannel::UpdatePlaceholderRenderTargets()
```

[Разбор связанной реализации](symbols-0836.md#sym-835035)

<a id="sym-837827"></a>

## FAvaBroadcastOutputChannel::UpdateOverridePlaceholder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 127 · prototype

```
void FAvaBroadcastOutputChannel::UpdateOverridePlaceholder()
```

[Разбор связанной реализации](symbols-0836.md#sym-835036)

<a id="sym-837828"></a>

## FAvaBroadcastOutputChannel::DrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 128 · prototype

```
void FAvaBroadcastOutputChannel::DrawPlaceholderWidget() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835038)

<a id="sym-837829"></a>

## FAvaBroadcastOutputChannel::IsValidChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 131 · prototype

```
bool FAvaBroadcastOutputChannel::IsValidChannel() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835040)

<a id="sym-837830"></a>

## FAvaBroadcastOutputChannel::StartChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 133 · prototype

```
bool FAvaBroadcastOutputChannel::StartChannelBroadcast()
```

[Разбор связанной реализации](symbols-0836.md#sym-835041)

<a id="sym-837831"></a>

## FAvaBroadcastOutputChannel::StopChannelBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 134 · prototype

```
void FAvaBroadcastOutputChannel::StopChannelBroadcast()
```

[Разбор связанной реализации](symbols-0836.md#sym-835042)

<a id="sym-837832"></a>

## FAvaBroadcastOutputChannel::AddMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 136 · prototype

```
UMediaOutput * FAvaBroadcastOutputChannel::AddMediaOutput(const UClass * InMediaOutputClass,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835043)

<a id="sym-837833"></a>

## FAvaBroadcastOutputChannel::AddMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 137 · prototype

```
void FAvaBroadcastOutputChannel::AddMediaOutput(UMediaOutput * InMediaOutput,const FAvaBroadcastMediaOutputInfo & InOutputInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835044)

<a id="sym-837834"></a>

## FAvaBroadcastOutputChannel::RemoveMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 138 · prototype

```
int32 FAvaBroadcastOutputChannel::RemoveMediaOutput(UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835045)

<a id="sym-837835"></a>

## FAvaBroadcastOutputChannel::OnMediaOutputModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 144 · prototype

```
void FAvaBroadcastOutputChannel::OnMediaOutputModified(UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835046)

Комментарий исходника

```
Called when the output is modified.
Propagates the configuration change accordingly.
```

<a id="sym-837836"></a>

## FAvaBroadcastOutputChannel::SetProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 146 · prototype

```
void FAvaBroadcastOutputChannel::SetProfileName(FName InProfileName)
```

[Разбор связанной реализации](symbols-0836.md#sym-835047)

<a id="sym-837837"></a>

## FAvaBroadcastOutputChannel::PostLoadMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 149 · prototype

```
void FAvaBroadcastOutputChannel::PostLoadMediaOutputs(bool bInIsProfileActive,FAvaBroadcastProfile * InProfile)
```

[Разбор связанной реализации](symbols-0836.md#sym-835048)

<a id="sym-837838"></a>

## FAvaBroadcastOutputChannel::PostLoadMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 151 · prototype

```
void FAvaBroadcastOutputChannel::PostLoadMediaOutputs(bool bInIsProfileActive,FName InProfileName,UAvaBroadcast * InBroadcast)
```

[Разбор связанной реализации](symbols-0836.md#sym-835049)

<a id="sym-837839"></a>

## FAvaBroadcastOutputChannel::UpdateRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 153 · prototype

```
void FAvaBroadcastOutputChannel::UpdateRenderTarget(UAvaPlayableGroup * InPlayableGroup,UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835050)

<a id="sym-837840"></a>

## FAvaBroadcastOutputChannel::UpdateAudioDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 154 · prototype

```
void FAvaBroadcastOutputChannel::UpdateAudioDevice(const FAudioDeviceHandle & InAudioDeviceHandle)
```

[Разбор связанной реализации](symbols-0836.md#sym-835051)

<a id="sym-837841"></a>

## FAvaBroadcastOutputChannel::GetLastActivePlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 155 · prototype

```
UAvaPlayableGroup * FAvaBroadcastOutputChannel::GetLastActivePlayableGroup() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835052)

<a id="sym-837842"></a>

## FAvaBroadcastOutputChannel::GetCurrentRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 157 · prototype

```
UTextureRenderTarget2D * FAvaBroadcastOutputChannel::GetCurrentRenderTarget(bool bInFallbackToPlaceholder) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835053)

<a id="sym-837843"></a>

## FAvaBroadcastOutputChannel::GetPlaceholderRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 158 · prototype

```
UTextureRenderTarget2D * FAvaBroadcastOutputChannel::GetPlaceholderRenderTarget() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835054)

<a id="sym-837844"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 160 · function

```
const TArray<UMediaOutput * > & FAvaBroadcastOutputChannel::GetMediaOutputs() const
```

Границы Ctags · строки 160–160

```
160 Возвращает MediaOutputs
```

<a id="sym-837845"></a>

## FAvaBroadcastOutputChannel::HasAnyLocalMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 163 · prototype

```
bool FAvaBroadcastOutputChannel::HasAnyLocalMediaOutputs() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835055)

Комментарий исходника

```
Returns true if this channel has a least one local media output.
```

<a id="sym-837846"></a>

## FAvaBroadcastOutputChannel::HasAnyRemoteMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 166 · prototype

```
bool FAvaBroadcastOutputChannel::HasAnyRemoteMediaOutputs() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835056)

Комментарий исходника

```
Returns true if this channel has a least one remote media output.
```

<a id="sym-837847"></a>

## FAvaBroadcastOutputChannel::IsMediaOutputRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 169 · prototype

```
bool FAvaBroadcastOutputChannel::IsMediaOutputRemote(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835057)

Комментарий исходника

```
Returns true if the Media Output object is associated to a remote server.
```

<a id="sym-837848"></a>

## FAvaBroadcastOutputChannel::GetMediaOutputServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 172 · prototype

```
const FString & FAvaBroadcastOutputChannel::GetMediaOutputServerName(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835058)

Комментарий исходника

```
Returns the server name associated with the Media Output object.
```

<a id="sym-837849"></a>

## FAvaBroadcastOutputChannel::GetRemoteMediaOutputs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 175 · prototype

```
TArray<UMediaOutput * > FAvaBroadcastOutputChannel::GetRemoteMediaOutputs() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835059)

Комментарий исходника

```
Returns the Media Output objects that are associated to a remote server.
```

<a id="sym-837850"></a>

## FAvaBroadcastOutputChannel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 177 · prototype

```
FAvaBroadcastOutputChannel::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAvaChannelChanged,const FAvaBroadcastOutputChannel &,EAvaBroadcastChannelChange)
```

Явное объявление · строки 177–177

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaChannelChanged,const FAvaBroadcastOutputChannel &,EAvaBroadcastChannelChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-837851"></a>

## FAvaBroadcastOutputChannel::GetOnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 178 · function

```
FOnAvaChannelChanged & FAvaBroadcastOutputChannel::GetOnChannelChanged()
```

Границы Ctags · строки 178–178

```
178 Возвращает OnChannelChanged
```

<a id="sym-837852"></a>

## FAvaBroadcastOutputChannel::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 184 · prototype

```
FAvaBroadcastOutputChannel::DECLARE_MULTICAST_DELEGATE_TwoParams(FMediaOutputStateChanged,const FAvaBroadcastOutputChannel & InChannel,const UMediaOutput * InMediaOutput)
```

Явное объявление · строки 184–184

```
Объявляет многоадресный делегат. Аргументы объявления — (FMediaOutputStateChanged,const FAvaBroadcastOutputChannel & InChannel,const UMediaOutput * InMediaOutput). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-837853"></a>

## FAvaBroadcastOutputChannel::GetOnMediaOutputStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 185 · function

```
FMediaOutputStateChanged & FAvaBroadcastOutputChannel::GetOnMediaOutputStateChanged()
```

Границы Ctags · строки 185–185

```
185 Возвращает OnMediaOutputStateChanged
```

<a id="sym-837854"></a>

## FAvaBroadcastOutputChannel::IsMediaOutputCompatible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 194 · prototype

```
bool FAvaBroadcastOutputChannel::IsMediaOutputCompatible(UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835060)

<a id="sym-837855"></a>

## FAvaBroadcastOutputChannel::UpdateViewportTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 195 · prototype

```
void FAvaBroadcastOutputChannel::UpdateViewportTarget()
```

[Разбор связанной реализации](symbols-0836.md#sym-835061)

<a id="sym-837856"></a>

## FAvaBroadcastOutputChannel::GetMediaCaptureForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 197 · prototype

```
UMediaCapture * FAvaBroadcastOutputChannel::GetMediaCaptureForOutput(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835062)

<a id="sym-837857"></a>

## FAvaBroadcastOutputChannel::StopCaptureForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 198 · prototype

```
void FAvaBroadcastOutputChannel::StopCaptureForOutput(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835063)

<a id="sym-837858"></a>

## FAvaBroadcastOutputChannel::TickPlaceholder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 200 · prototype

```
void FAvaBroadcastOutputChannel::TickPlaceholder(float)
```

[Разбор связанной реализации](symbols-0836.md#sym-835064)

<a id="sym-837859"></a>

## FAvaBroadcastOutputChannel::StartPlaceholderTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 201 · prototype

```
void FAvaBroadcastOutputChannel::StartPlaceholderTick()
```

[Разбор связанной реализации](symbols-0836.md#sym-835065)

<a id="sym-837860"></a>

## FAvaBroadcastOutputChannel::StopPlaceholderTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 202 · prototype

```
void FAvaBroadcastOutputChannel::StopPlaceholderTick()
```

[Разбор связанной реализации](symbols-0836.md#sym-835066)

<a id="sym-837861"></a>

## FAvaBroadcastOutputChannel::OnAvaMediaCaptureStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 204 · prototype

```
void FAvaBroadcastOutputChannel::OnAvaMediaCaptureStateChanged(const UMediaCapture * InMediaCapture,const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835067)

<a id="sym-837862"></a>

## FAvaBroadcastOutputChannel::UpdateChannelResources

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 214 · prototype

```
void FAvaBroadcastOutputChannel::UpdateChannelResources(bool bInIsProfileActive)
```

[Разбор связанной реализации](symbols-0836.md#sym-835068)

Комментарий исходника

```
Updates Channel's Data and Resources.
The resources are going to be allocated if the profile is active or released if not.
This will also update the render targets according to the current configuration.
@param bInIsProfileActive Indicate if the parent profile is active.
```

<a id="sym-837863"></a>

## FAvaBroadcastOutputChannel::DetermineRenderTargetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 216 · prototype

```
FIntPoint FAvaBroadcastOutputChannel::DetermineRenderTargetSize() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835069)

<a id="sym-837864"></a>

## FAvaBroadcastOutputChannel::DetermineRenderTargetFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 217 · prototype

```
EPixelFormat FAvaBroadcastOutputChannel::DetermineRenderTargetFormat() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835070)

<a id="sym-837865"></a>

## FAvaBroadcastOutputChannel::GetDefaultMediaOutputSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 219 · prototype

```
FIntPoint FAvaBroadcastOutputChannel::GetDefaultMediaOutputSize(EAvaBroadcastChannelType InChannelType)
```

[Разбор связанной реализации](symbols-0836.md#sym-835071)

<a id="sym-837866"></a>

## FAvaBroadcastOutputChannel::GetDefaultMediaOutputFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 220 · prototype

```
EPixelFormat FAvaBroadcastOutputChannel::GetDefaultMediaOutputFormat()
```

[Разбор связанной реализации](symbols-0836.md#sym-835072)

<a id="sym-837867"></a>

## FAvaBroadcastOutputChannel::GetViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 222 · function

```
const FAvaViewportQualitySettings & FAvaBroadcastOutputChannel::GetViewportQualitySettings() const
```

Границы Ctags · строки 222–222

```
222 Возвращает QualitySettings
```

<a id="sym-837868"></a>

## FAvaBroadcastOutputChannel::SetViewportQualitySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 223 · prototype

```
void FAvaBroadcastOutputChannel::SetViewportQualitySettings(const FAvaViewportQualitySettings & InQualitySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835073)

<a id="sym-837869"></a>

## FAvaBroadcastOutputChannel::EmplaceMessageForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 304 · prototype

```
FString & FAvaBroadcastOutputChannel::EmplaceMessageForOutput(const UMediaOutput * InMediaOutput,EAvaBroadcastIssueSeverity InSeverity) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835074)

<a id="sym-837870"></a>

## FAvaBroadcastOutputChannel::GetLocalSeverityForOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 305 · prototype

```
EAvaBroadcastIssueSeverity FAvaBroadcastOutputChannel::GetLocalSeverityForOutput(const UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835075)

<a id="sym-837871"></a>

## FAvaBroadcastOutputChannel::ResetLocalMediaOutputStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/AvaBroadcastOutputChannel.h, строка 306 · prototype

```
void FAvaBroadcastOutputChannel::ResetLocalMediaOutputStatus(const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0836.md#sym-835076)

<a id="sym-837872"></a>

## IAvaBroadcastOutputChannelViewInterface::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/Channel/IAvaBroadcastOutputChannelViewInterface.h, строка 21 · prototype

```
void IAvaBroadcastOutputChannelViewInterface::SetChannelName(const FText & InChannelName)
```

Явное объявление · строки 21–21

```
21 Событие IAvaBroadcastOutputChannelViewInterface::SetChannelName допускает переопределение в Blueprint. Нативная точка реализации — SetChannelName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-837873"></a>

## IAvaBroadcastSettings::GetChannelClearColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/IAvaBroadcastSettings.h, строка 18 · prototype

```
const FLinearColor & IAvaBroadcastSettings::GetChannelClearColor() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837874"></a>

## IAvaBroadcastSettings::GetDefaultPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/IAvaBroadcastSettings.h, строка 19 · prototype

```
EPixelFormat IAvaBroadcastSettings::GetDefaultPixelFormat() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837875"></a>

## IAvaBroadcastSettings::GetDefaultResolution

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/IAvaBroadcastSettings.h, строка 20 · prototype

```
const FIntPoint & IAvaBroadcastSettings::GetDefaultResolution() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837876"></a>

## IAvaBroadcastSettings::IsDrawPlaceholderWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/IAvaBroadcastSettings.h, строка 21 · prototype

```
bool IAvaBroadcastSettings::IsDrawPlaceholderWidget() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837877"></a>

## IAvaBroadcastSettings::GetPlaceholderWidgetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/IAvaBroadcastSettings.h, строка 22 · prototype

```
const FSoftObjectPath & IAvaBroadcastSettings::GetPlaceholderWidgetClass() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837878"></a>

## IAvaBroadcastSettings::~IAvaBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/IAvaBroadcastSettings.h, строка 25 · prototype

```
IAvaBroadcastSettings::~IAvaBroadcastSettings()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837879"></a>

## UAvaBroadcastDisplayMediaOutput::UAvaBroadcastDisplayMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.h, строка 19 · prototype

```
UAvaBroadcastDisplayMediaOutput::UAvaBroadcastDisplayMediaOutput(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0836.md#sym-835293)

<a id="sym-837880"></a>

## UAvaBroadcastDisplayMediaOutput::Validate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.h, строка 27 · prototype

```
bool UAvaBroadcastDisplayMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835294)

<a id="sym-837881"></a>

## UAvaBroadcastDisplayMediaOutput::GetRequestedSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.h, строка 28 · prototype

```
FIntPoint UAvaBroadcastDisplayMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835295)

<a id="sym-837882"></a>

## UAvaBroadcastDisplayMediaOutput::GetRequestedPixelFormat

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.h, строка 29 · prototype

```
EPixelFormat UAvaBroadcastDisplayMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835296)

<a id="sym-837883"></a>

## UAvaBroadcastDisplayMediaOutput::GetConversionOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.h, строка 30 · prototype

```
EMediaCaptureConversionOperation UAvaBroadcastDisplayMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835297)

<a id="sym-837884"></a>

## UAvaBroadcastDisplayMediaOutput::CreateMediaCaptureImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutput.h, строка 33 · prototype

```
UMediaCapture * UAvaBroadcastDisplayMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0836.md#sym-835298)

<a id="sym-837885"></a>

## IAvaBroadcastDeviceProviderProxyManager::~IAvaBroadcastDeviceProviderProxyManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 15 · prototype

```
IAvaBroadcastDeviceProviderProxyManager::~IAvaBroadcastDeviceProviderProxyManager()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837886"></a>

## IAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 17 · prototype

```
const FAvaBroadcastDeviceProviderWrapper * IAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderWrapper(FName InDeviceProviderName) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837887"></a>

## IAvaBroadcastDeviceProviderProxyManager::GetDeviceProvidersForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 20 · prototype

```
TArray<const IMediaIOCoreDeviceProvider * > IAvaBroadcastDeviceProviderProxyManager::GetDeviceProvidersForServer(const FString & InServerName) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837888"></a>

## IAvaBroadcastDeviceProviderProxyManager::FindServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 23 · prototype

```
FString IAvaBroadcastDeviceProviderProxyManager::FindServerNameForDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837889"></a>

## IAvaBroadcastDeviceProviderProxyManager::IsLocalDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 26 · prototype

```
bool IAvaBroadcastDeviceProviderProxyManager::IsLocalDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837890"></a>

## IAvaBroadcastDeviceProviderProxyManager::Install

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 29 · prototype

```
void IAvaBroadcastDeviceProviderProxyManager::Install(const FString & InServerName,const FAvaBroadcastDeviceProviderDataList & InDeviceProviderDataList)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837891"></a>

## IAvaBroadcastDeviceProviderProxyManager::Uninstall

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 32 · prototype

```
void IAvaBroadcastDeviceProviderProxyManager::Uninstall(const FString & InServerName)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837892"></a>

## IAvaBroadcastDeviceProviderProxyManager::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 35 · prototype

```
TSet<FString> IAvaBroadcastDeviceProviderProxyManager::GetServerNames() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837893"></a>

## IAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderDataListForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 38 · prototype

```
const TSharedPtr<const FAvaBroadcastDeviceProviderDataList> IAvaBroadcastDeviceProviderProxyManager::GetDeviceProviderDataListForServer(const FString & InServerName) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837894"></a>

## IAvaBroadcastDeviceProviderProxyManager::GetLocalServerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Broadcast/OutputDevices/IAvaBroadcastDeviceProviderProxyManager.h, строка 41 · prototype

```
FString IAvaBroadcastDeviceProviderProxyManager::GetLocalServerName() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837895"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-837896"></a>

## IAvaMediaModule::IsModuleLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 41 · function

```
bool IAvaMediaModule::IsModuleLoaded()
```

AST · строки 41–45

```
43 Объявляет — static const FName ModuleName = TEXT("AvalancheMedia");
44 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-837897"></a>

## IAvaMediaModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 47 · function

```
IAvaMediaModule & IAvaMediaModule::Get()
```

Границы Ctags · строки 47–51

```
49 Объявляет — static const FName ModuleName = TEXT("AvalancheMedia");
50 Возвращает FModuleManager::LoadModuleChecked<IAvaMediaModule>(ModuleName)
```

<a id="sym-837898"></a>

## IAvaMediaModule::IsPlaybackClientStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 56 · prototype

```
bool IAvaMediaModule::IsPlaybackClientStarted() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837899"></a>

## IAvaMediaModule::StartPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 62 · prototype

```
void IAvaMediaModule::StartPlaybackClient()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837900"></a>

## IAvaMediaModule::StopPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 67 · prototype

```
void IAvaMediaModule::StopPlaybackClient()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837901"></a>

## IAvaMediaModule::IsPlaybackServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 72 · prototype

```
bool IAvaMediaModule::IsPlaybackServerStarted() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837902"></a>

## IAvaMediaModule::StartPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 78 · prototype

```
void IAvaMediaModule::StartPlaybackServer(const FString & InPlaybackServerName)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837903"></a>

## IAvaMediaModule::StopPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 83 · prototype

```
void IAvaMediaModule::StopPlaybackServer()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837904"></a>

## IAvaMediaModule::GetPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 85 · prototype

```
IAvaPlaybackClient & IAvaMediaModule::GetPlaybackClient()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837905"></a>

## IAvaMediaModule::GetPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 86 · prototype

```
IAvaPlaybackServer * IAvaMediaModule::GetPlaybackServer() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837906"></a>

## IAvaMediaModule::GetDeviceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 87 · prototype

```
const IMediaIOCoreDeviceProvider * IAvaMediaModule::GetDeviceProvider(FName InProviderName,const FMediaIOOutputConfiguration * InMediaIOOutputConfiguration) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837907"></a>

## IAvaMediaModule::GetDeviceProvidersForServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 88 · prototype

```
TArray<const IMediaIOCoreDeviceProvider * > IAvaMediaModule::GetDeviceProvidersForServer(const FString & InServerName) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837908"></a>

## IAvaMediaModule::GetServerNameForDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 89 · prototype

```
FString IAvaMediaModule::GetServerNameForDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837909"></a>

## IAvaMediaModule::IsLocalDevice

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 90 · prototype

```
bool IAvaMediaModule::IsLocalDevice(const FName & InDeviceProviderName,const FName & InDeviceName) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837910"></a>

## IAvaMediaModule::LaunchGameModeLocalPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 95 · prototype

```
void IAvaMediaModule::LaunchGameModeLocalPlaybackServer()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837911"></a>

## IAvaMediaModule::StopGameModeLocalPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 100 · prototype

```
void IAvaMediaModule::StopGameModeLocalPlaybackServer()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837912"></a>

## IAvaMediaModule::IsGameModeLocalPlaybackServerLaunched

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 105 · prototype

```
bool IAvaMediaModule::IsGameModeLocalPlaybackServerLaunched() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837913"></a>

## IAvaMediaModule::GetBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 110 · prototype

```
const IAvaBroadcastSettings & IAvaMediaModule::GetBroadcastSettings() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837914"></a>

## IAvaMediaModule::GetAvaInstanceSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 120 · prototype

```
const FAvaInstanceSettings & IAvaMediaModule::GetAvaInstanceSettings() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837915"></a>

## IAvaMediaModule::GetPlayableSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 126 · prototype

```
const FAvaPlayableSettings & IAvaMediaModule::GetPlayableSettings() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837916"></a>

## IAvaMediaModule::IsLocalPlaybackManagerAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 131 · prototype

```
bool IAvaMediaModule::IsLocalPlaybackManagerAvailable() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837917"></a>

## IAvaMediaModule::GetLocalPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 136 · prototype

```
FAvaPlaybackManager & IAvaMediaModule::GetLocalPlaybackManager() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837918"></a>

## IAvaMediaModule::IsManagedInstanceCacheAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 141 · prototype

```
bool IAvaMediaModule::IsManagedInstanceCacheAvailable() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837919"></a>

## IAvaMediaModule::GetManagedInstanceCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 146 · prototype

```
FAvaRundownManagedInstanceCache & IAvaMediaModule::GetManagedInstanceCache() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837920"></a>

## IAvaMediaModule::IsAvaMediaSyncProviderFeatureAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 151 · prototype

```
bool IAvaMediaModule::IsAvaMediaSyncProviderFeatureAvailable() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837921"></a>

## IAvaMediaModule::GetAvaMediaSyncProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 156 · prototype

```
IAvaMediaSyncProvider * IAvaMediaModule::GetAvaMediaSyncProvider() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837922"></a>

## IAvaMediaModule::NotifyMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 161 · prototype

```
void IAvaMediaModule::NotifyMapChangedEvent(UWorld * InWorld,EAvaMediaMapChangeType InEventType)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837923"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 166 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAvaMediaSyncProviderChanged,IAvaMediaSyncProvider *)
```

Явное объявление · строки 166–166

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaMediaSyncProviderChanged,IAvaMediaSyncProvider *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837924"></a>

## IAvaMediaModule::GetOnAvaMediaSyncProviderChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 167 · prototype

```
FOnAvaMediaSyncProviderChanged & IAvaMediaModule::GetOnAvaMediaSyncProviderChanged()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837925"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 172 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAvaMediaSyncPackageModified,IAvaMediaSyncProvider *,const FName &)
```

Явное объявление · строки 172–172

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaMediaSyncPackageModified,IAvaMediaSyncProvider *,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-837926"></a>

## IAvaMediaModule::GetOnAvaMediaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 173 · prototype

```
FOnAvaMediaSyncPackageModified & IAvaMediaModule::GetOnAvaMediaSyncPackageModified()
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837927"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 175 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMapChangedEvent,UWorld *,EAvaMediaMapChangeType)
```

Явное объявление · строки 175–175

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMapChangedEvent,UWorld *,EAvaMediaMapChangeType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-837928"></a>

## IAvaMediaModule::GetOnMapChangedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 176 · prototype

```
FOnMapChangedEvent & IAvaMediaModule::GetOnMapChangedEvent()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837929"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 178 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE(FOnAvaPlaybackClientStarted)
```

Явное объявление · строки 178–178

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaPlaybackClientStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-837930"></a>

## IAvaMediaModule::GetOnAvaPlaybackClientStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 179 · prototype

```
FOnAvaPlaybackClientStarted & IAvaMediaModule::GetOnAvaPlaybackClientStarted()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837931"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 181 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE(FOnAvaPlaybackClientStopped)
```

Явное объявление · строки 181–181

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaPlaybackClientStopped). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-837932"></a>

## IAvaMediaModule::GetAvaPlaybackClientStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 182 · prototype

```
FOnAvaPlaybackClientStopped & IAvaMediaModule::GetAvaPlaybackClientStopped()
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837933"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 184 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE(FOnAvaPlaybackServerStarted)
```

Явное объявление · строки 184–184

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaPlaybackServerStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-837934"></a>

## IAvaMediaModule::GetOnAvaPlaybackServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 185 · prototype

```
FOnAvaPlaybackServerStarted & IAvaMediaModule::GetOnAvaPlaybackServerStarted()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837935"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 187 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE(FOnAvaPlaybackServerStopped)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaPlaybackServerStopped). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-837936"></a>

## IAvaMediaModule::GetAvaPlaybackServerStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 188 · prototype

```
FOnAvaPlaybackServerStopped & IAvaMediaModule::GetAvaPlaybackServerStopped()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837937"></a>

## IAvaMediaModule::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 191 · prototype

```
IAvaMediaModule::DECLARE_DELEGATE_OneParam(FGetEditorViewportClient,FCommonViewportClient **)
```

Явное объявление · строки 191–191

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetEditorViewportClient,FCommonViewportClient **). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837938"></a>

## IAvaMediaModule::GetEditorViewportClientDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 192 · prototype

```
FGetEditorViewportClient & IAvaMediaModule::GetEditorViewportClientDelegate()
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837939"></a>

## IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 194 · prototype

```
IAvaMediaModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRundownServerEvent,TSharedPtr<IAvaRundownServer>)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRundownServerEvent,TSharedPtr<IAvaRundownServer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837940"></a>

## IAvaMediaModule::GetOnRundownServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 195 · prototype

```
FOnRundownServerEvent & IAvaMediaModule::GetOnRundownServerStarted()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837941"></a>

## IAvaMediaModule::GetOnRundownServerStopping

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 196 · prototype

```
FOnRundownServerEvent & IAvaMediaModule::GetOnRundownServerStopping()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837942"></a>

## IAvaMediaModule::IsRundownServerStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 201 · prototype

```
bool IAvaMediaModule::IsRundownServerStarted() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837943"></a>

## IAvaMediaModule::StartRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 207 · prototype

```
void IAvaMediaModule::StartRundownServer(const FString & InServerName)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837944"></a>

## IAvaMediaModule::StopRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 212 · prototype

```
void IAvaMediaModule::StopRundownServer()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837945"></a>

## IAvaMediaModule::GetRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 217 · prototype

```
TSharedPtr<IAvaRundownServer> IAvaMediaModule::GetRundownServer() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837946"></a>

## IAvaMediaModule::MakeDetachedRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 225 · prototype

```
TSharedPtr<IAvaRundownServer> IAvaMediaModule::MakeDetachedRundownServer(const FString & InServerName)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837947"></a>

## IAvaMediaModule::GetDeviceProviderProxyManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 230 · prototype

```
IAvaBroadcastDeviceProviderProxyManager & IAvaMediaModule::GetDeviceProviderProxyManager()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837948"></a>

## IAvaMediaModule::GetPlayableRemoteControlPresetInfoCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/IAvaMediaModule.h, строка 233 · prototype

```
IAvaPlayableRemoteControlPresetInfoCache & IAvaMediaModule::GetPlayableRemoteControlPresetInfoCache() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837949"></a>

## FAvaMediaSyncConnectionInfo::FAvaMediaSyncConnectionInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 60 · prototype

```
FAvaMediaSyncConnectionInfo::FAvaMediaSyncConnectionInfo()
```

[Разбор связанной реализации](symbols-0836.md#sym-835441)

Комментарий исходника

```
Default constructor
```

<a id="sym-837950"></a>

## FAvaMediaSyncConnectionInfo::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 63 · prototype

```
FString FAvaMediaSyncConnectionInfo::ToString() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835442)

Комментарий исходника

```
Returns debug string for this message
```

<a id="sym-837951"></a>

## FAvaMediaSyncConnectionInfo::GetBasename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 66 · prototype

```
FString FAvaMediaSyncConnectionInfo::GetBasename(const FString & InPath)
```

[Разбор связанной реализации](symbols-0836.md#sym-835443)

Комментарий исходника

```
Internal helper to return the last portion of a path, similar to the Unix basename command. Trailing directory separators are ignored
```

<a id="sym-837952"></a>

## FAvaMediaSyncConnectionInfo::GetHumanReadableInstanceType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 69 · prototype

```
FText FAvaMediaSyncConnectionInfo::GetHumanReadableInstanceType() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835444)

Комментарий исходника

```
Returns user friendly instance type for display
```

<a id="sym-837953"></a>

## FAvaMediaSyncResponse::FAvaMediaSyncResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 91 · prototype

```
FAvaMediaSyncResponse::FAvaMediaSyncResponse()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837954"></a>

## FAvaMediaSyncResponse::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 94 · function

```
bool FAvaMediaSyncResponse::IsValid() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EAvaMediaSyncResponseResult::Success.

AST · строки 94–97

```
96 Возвращает Status == EAvaMediaSyncResponseResult::Success
```

<a id="sym-837955"></a>

## FAvaMediaSyncResponse::HasError

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 100 · function

```
bool FAvaMediaSyncResponse::HasError() const
```

AST · строки 100–103

```
102 Возвращает Status == EAvaMediaSyncResponseResult::Error && !ErrorText.IsEmpty()
```

<a id="sym-837956"></a>

## FAvaMediaSyncResponse::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 106 · function

```
FString FAvaMediaSyncResponse::ToString() const
```

AST · строки 106–115

```
108 Возвращает FString::Printf( TEXT("Status: %s, ErrorText: %s, StatusText: %s (ConnectionInfo: %s)"), *UEnum::GetValueAsString(Status), *ErrorText.ToString(), *StatusText.ToString(), *ConnectionInfo.ToString() )
```

<a id="sym-837957"></a>

## FAvaMediaSyncCompareResponse::FAvaMediaSyncCompareResponse

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 128 · prototype

```
FAvaMediaSyncCompareResponse::FAvaMediaSyncCompareResponse()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837958"></a>

## FAvaMediaSyncCompareResponse::ToString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSyncProviderFeatureTypes.h, строка 131 · function

```
FString FAvaMediaSyncCompareResponse::ToString() const
```

AST · строки 131–139

```
133 Объявляет — const FString SyncResponseText = Super::ToString();
134 Возвращает FString::Printf( TEXT("%s, bNeedsSynchronization: %s"), *SyncResponseText, bNeedsSynchronization ? TEXT("true") : TEXT("false") )
```

<a id="sym-837959"></a>

## FAvaMediaSynchronizedEvent::FAvaMediaSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSynchronizedEvent.h, строка 16 · function

```
FAvaMediaSynchronizedEvent::FAvaMediaSynchronizedEvent(const FString & InSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 16–20

```
17 Инициализирует — : Signature(InSignature) , Function(MoveTemp(InFunction))
19 Пустое тело функции.
```

<a id="sym-837960"></a>

## FAvaMediaSynchronizedEvent::FAvaMediaSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSynchronizedEvent.h, строка 22 · function

```
FAvaMediaSynchronizedEvent::FAvaMediaSynchronizedEvent(FString && InSignature,TUniqueFunction<void ()> InFunction)
```

AST · строки 22–26

```
23 Инициализирует — : Signature(MoveTemp(InSignature)) , Function(MoveTemp(InFunction))
25 Пустое тело функции.
```

<a id="sym-837961"></a>

## FAvaMediaSynchronizedEvent::~FAvaMediaSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/AvaMediaSynchronizedEvent.h, строка 28 · prototype

```
FAvaMediaSynchronizedEvent::~FAvaMediaSynchronizedEvent()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837962"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 9 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAvaMediaSyncResponse,const TSharedPtr<FAvaMediaSyncResponse> &)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAvaMediaSyncResponse,const TSharedPtr<FAvaMediaSyncResponse> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837963"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAvaMediaSyncCompareResponse,const TSharedPtr<FAvaMediaSyncCompareResponse> &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAvaMediaSyncCompareResponse,const TSharedPtr<FAvaMediaSyncCompareResponse> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837964"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAvaMediaSyncPackageModified,const FName &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaMediaSyncPackageModified,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837965"></a>

## IAvaMediaSyncProvider::~IAvaMediaSyncProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 27 · prototype

```
IAvaMediaSyncProvider::~IAvaMediaSyncProvider()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837966"></a>

## IAvaMediaSyncProvider::GetModularFeatureName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 29 · function

```
FName IAvaMediaSyncProvider::GetModularFeatureName()
```

AST · строки 29–33

```
31 Объявляет — static const FName FeatureName = TEXT("MotionDesign_Feature_Sync");
32 Возвращает FeatureName
```

<a id="sym-837967"></a>

## IAvaMediaSyncProvider::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 36 · prototype

```
IAvaMediaSyncProvider * IAvaMediaSyncProvider::Get()
```

[Разбор связанной реализации](symbols-0836.md#sym-835460)

Комментарий исходника

```
Returns the first registered implementation based on GetModularFeatureName(), if there is one available
```

<a id="sym-837968"></a>

## IAvaMediaSyncProvider::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 39 · prototype

```
FName IAvaMediaSyncProvider::GetName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837969"></a>

## IAvaMediaSyncProvider::SyncToAll

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 47 · prototype

```
void IAvaMediaSyncProvider::SyncToAll(const TArray<FName> & InPackageNames)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837970"></a>

## IAvaMediaSyncProvider::PushToRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 58 · prototype

```
void IAvaMediaSyncProvider::PushToRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncResponse & DoneDelegate=FOnAvaMediaSyncResponse ())
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837971"></a>

## IAvaMediaSyncProvider::PullFromRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 69 · prototype

```
void IAvaMediaSyncProvider::PullFromRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncResponse & DoneDelegate=FOnAvaMediaSyncResponse ())
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837972"></a>

## IAvaMediaSyncProvider::CompareWithRemote

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 84 · prototype

```
void IAvaMediaSyncProvider::CompareWithRemote(const FString & InRemoteName,const TArray<FName> & InPackageNames,const FOnAvaMediaSyncCompareResponse & DoneDelegate=FOnAvaMediaSyncCompareResponse ())
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837973"></a>

## IAvaMediaSyncProvider::GetOnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSyncProvider.h, строка 87 · prototype

```
FOnAvaMediaSyncPackageModified & IAvaMediaSyncProvider::GetOnAvaSyncPackageModified()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837974"></a>

## IAvaMediaSynchronizedEventDispatcher::PushEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventDispatcher.h, строка 41 · prototype

```
bool IAvaMediaSynchronizedEventDispatcher::PushEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837975"></a>

## IAvaMediaSynchronizedEventDispatcher::GetEventState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventDispatcher.h, строка 46 · prototype

```
EAvaMediaSynchronizedEventState IAvaMediaSynchronizedEventDispatcher::GetEventState(const FString & InEventSignature) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837976"></a>

## IAvaMediaSynchronizedEventDispatcher::DispatchEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventDispatcher.h, строка 51 · prototype

```
void IAvaMediaSynchronizedEventDispatcher::DispatchEvents()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837977"></a>

## IAvaMediaSynchronizedEventDispatcher::~IAvaMediaSynchronizedEventDispatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventDispatcher.h, строка 53 · prototype

```
IAvaMediaSynchronizedEventDispatcher::~IAvaMediaSynchronizedEventDispatcher()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837978"></a>

## IAvaMediaSynchronizedEventsFeature::GetModularFeatureName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 23 · function

```
FName IAvaMediaSynchronizedEventsFeature::GetModularFeatureName()
```

AST · строки 23–27

```
25 Объявляет — static const FName FeatureName = TEXT("AvaMediaSynchonizedEventsFeature");
26 Возвращает FeatureName
```

<a id="sym-837979"></a>

## IAvaMediaSynchronizedEventsFeature::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 30 · prototype

```
FName IAvaMediaSynchronizedEventsFeature::GetName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837980"></a>

## IAvaMediaSynchronizedEventsFeature::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 33 · prototype

```
FText IAvaMediaSynchronizedEventsFeature::GetDisplayName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837981"></a>

## IAvaMediaSynchronizedEventsFeature::GetDisplayDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 36 · prototype

```
FText IAvaMediaSynchronizedEventsFeature::GetDisplayDescription() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837982"></a>

## IAvaMediaSynchronizedEventsFeature::GetPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 42 · prototype

```
int32 IAvaMediaSynchronizedEventsFeature::GetPriority() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837983"></a>

## IAvaMediaSynchronizedEventsFeature::GetDefaultPriority

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 45 · function

```
int32 IAvaMediaSynchronizedEventsFeature::GetDefaultPriority()
```

AST · строки 45–50

```
48 Объявляет — constexpr int32 DefaultImportPriority = 100;
49 Возвращает DefaultImportPriority
```

<a id="sym-837984"></a>

## IAvaMediaSynchronizedEventsFeature::CreateDispatcher

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 59 · prototype

```
TSharedPtr<IAvaMediaSynchronizedEventDispatcher> IAvaMediaSynchronizedEventsFeature::CreateDispatcher(const FString & InSignature)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-837985"></a>

## IAvaMediaSynchronizedEventsFeature::~IAvaMediaSynchronizedEventsFeature

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/ModularFeature/IAvaMediaSynchronizedEventsFeature.h, строка 62 · prototype

```
IAvaMediaSynchronizedEventsFeature::~IAvaMediaSynchronizedEventsFeature()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-837986"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaPlayable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-837987"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlayableEndPlayOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-837988"></a>

## UAvaPlayable::Create

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 98 · prototype

```
UAvaPlayable * UAvaPlayable::Create(UObject * InOuter,const FPlayableCreationInfo & InPlayableInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835466)

Комментарий исходника

```
Factory method for the playables.
This will create the appropriate playable object and initialize it (calling InitPlayable).
This will setup the playable group appropriately, but will not load the asset.
```

<a id="sym-837989"></a>

## UAvaPlayable::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 100 · prototype

```
UAvaPlayable::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSequenceEvent,UAvaPlayable *,FName,EAvaPlayableSequenceEventType)
```

Явное объявление · строки 100–100

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSequenceEvent,UAvaPlayable *,FName,EAvaPlayableSequenceEventType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-837990"></a>

## UAvaPlayable::OnSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 101 · function

```
FOnSequenceEvent & UAvaPlayable::OnSequenceEvent()
```

Границы Ctags · строки 101–101

```
101 Возвращает OnSequenceEventDelegate
```

<a id="sym-837991"></a>

## UAvaPlayable::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 103 · prototype

```
UAvaPlayable::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnTransitionEvent,UAvaPlayable *,UAvaPlayableTransition *,EAvaPlayableTransitionEventFlags)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransitionEvent,UAvaPlayable *,UAvaPlayableTransition *,EAvaPlayableTransitionEventFlags). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-837992"></a>

## UAvaPlayable::OnTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 104 · function

```
FOnTransitionEvent & UAvaPlayable::OnTransitionEvent()
```

Границы Ctags · строки 104–104

```
104 Возвращает OnTransitionEventDelegate
```

<a id="sym-837993"></a>

## UAvaPlayable::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 106 · prototype

```
UAvaPlayable::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlayableStatusChanged,UAvaPlayable *)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayableStatusChanged,UAvaPlayable *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-837994"></a>

## UAvaPlayable::OnPlayableStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 107 · function

```
FOnPlayableStatusChanged & UAvaPlayable::OnPlayableStatusChanged()
```

Границы Ctags · строки 107–107

```
107 Возвращает OnPlayableStatusChangedDelegate
```

<a id="sym-837995"></a>

## UAvaPlayable::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 109 · function

```
bool UAvaPlayable::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,bool bInInitiallyVisible,const FString & InLoadOptions=FString ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-837996"></a>

## UAvaPlayable::UnloadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 110 · function

```
bool UAvaPlayable::UnloadAsset()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-837997"></a>

## UAvaPlayable::GetSourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 111 · prototype

```
const FSoftObjectPath & UAvaPlayable::GetSourceAssetPath() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835467)

<a id="sym-837998"></a>

## UAvaPlayable::GetPlayableStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 112 · function

```
EAvaPlayableStatus UAvaPlayable::GetPlayableStatus() const
```

AST · строки 112–112

```
112 Возвращает EAvaPlayableStatus::Unknown
```

<a id="sym-837999"></a>

## UAvaPlayable::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 113 · function

```
IAvaSceneInterface * UAvaPlayable::GetSceneInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–113

```
113 Возвращает nullptr
```

<a id="sym-838000"></a>

## UAvaPlayable::ExecuteAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 114 · prototype

```
EAvaPlayableCommandResult UAvaPlayable::ExecuteAnimationCommand(EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimPlaySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835468)

