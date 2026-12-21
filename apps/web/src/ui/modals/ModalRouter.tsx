import { Suspense } from 'react'
import { lineageFacts } from '../../game/model/lineage-facts'
import { fallenTribes } from '../../game/model/tribe-end'
import { lazyWithRetry as lazy } from '../../shared/lazyWithRetry'
import type { WorldState, OrganismState } from '../../shared/types'
import type { LineageStrategy } from '../../simulation/sandbox'
import { useUIStore } from '../../state/store'

const LanguageModal = lazy(() => import('./LanguageModal').then((m) => ({ default: m.LanguageModal })))
const ChroniclesModal = lazy(() => import('./ChroniclesModal').then((m) => ({ default: m.ChroniclesModal })))
const GoalsModal = lazy(() => import('./GoalsModal').then((m) => ({ default: m.GoalsModal })))
const AchievementsModal = lazy(() =>
  import('./AchievementsModal').then((m) => ({ default: m.AchievementsModal })),
)
const FamilyTreeModal = lazy(() => import('./FamilyTreeModal').then((m) => ({ default: m.FamilyTreeModal })))
const OrgSearchModal = lazy(() => import('./OrgSearchModal').then((m) => ({ default: m.OrgSearchModal })))
const StatsModal = lazy(() => import('./StatsModal').then((m) => ({ default: m.StatsModal })))
const ConversationsModal = lazy(() =>
  import('./ConversationsModal').then((m) => ({ default: m.ConversationsModal })),
)
const LifeModal = lazy(() => import('./LifeModal').then((m) => ({ default: m.LifeModal })))
const AboutModal = lazy(() => import('./AboutModal').then((m) => ({ default: m.AboutModal })))
const AllLineagesModal = lazy(() =>
  import('./AllLineagesModal').then((m) => ({ default: m.AllLineagesModal })),
)
const NotableOrgsModal = lazy(() =>
  import('./NotableOrgsModal').then((m) => ({ default: m.NotableOrgsModal })),
)
const DesktopSettingsModal = lazy(() =>
  import('./DesktopSettingsModal').then((m) => ({ default: m.DesktopSettingsModal })),
)

interface LineageInfo {
  count: number
  minGen: number
  maxGen: number
  orgs: OrganismState[]
}

interface Props {
  world: WorldState
  lineages: Record<string, LineageInfo>
  onGuide?: (lineageId: string, strategy: LineageStrategy) => Promise<boolean>
}

export function ModalRouter({ world, lineages, onGuide }: Props) {
  const showLanguages = useUIStore((s) => s.showLanguages)
  const showChronicles = useUIStore((s) => s.showChronicles)
  const showFamilyTree = useUIStore((s) => s.showFamilyTree)
  const showAchievements = useUIStore((s) => s.showAchievements)
  const closeAchievements = useUIStore((s) => s.closeAchievements)
  const showGoals = useUIStore((s) => s.showGoals)
  const closeGoals = useUIStore((s) => s.closeGoals)
  const familyTreeFocus = useUIStore((s) => s.familyTreeFocus)
  const showOrgSearch = useUIStore((s) => s.showOrgSearch)
  const showStats = useUIStore((s) => s.showStats)
  const showAllLineages = useUIStore((s) => s.showAllLineages)
  const showAbout = useUIStore((s) => s.showAbout)
  const showNotable = useUIStore((s) => s.showNotable)
  const showDesktopSettings = useUIStore((s) => s.showDesktopSettings)
  const convoOrgId = useUIStore((s) => s.convoOrgId)
  const lifeOrg = useUIStore((s) => s.lifeOrg)

  const closeLanguages = useUIStore((s) => s.closeLanguages)
  const closeChronicles = useUIStore((s) => s.closeChronicles)
  const closeFamilyTree = useUIStore((s) => s.closeFamilyTree)
  const closeOrgSearch = useUIStore((s) => s.closeOrgSearch)
  const closeStats = useUIStore((s) => s.closeStats)
  const closeAllLineages = useUIStore((s) => s.closeAllLineages)
  const closeAbout = useUIStore((s) => s.closeAbout)
  const closeNotable = useUIStore((s) => s.closeNotable)
  const closeDesktopSettings = useUIStore((s) => s.closeDesktopSettings)
  const closeConvo = useUIStore((s) => s.closeConvo)
  const closeLife = useUIStore((s) => s.closeLife)
  const followOrg = useUIStore((s) => s.followOrg)

  return (
    <>
      <Suspense fallback={null}>
        {showLanguages && (
          <LanguageModal
            organisms={world.organisms.filter((o) => o.alive)}
            lineageWords={world.lineage_words}
            sexWords={world.sex_words}
            onClose={closeLanguages}
            lineageNames={world.lineage_names}
          />
        )}
        {showChronicles && (
          <ChroniclesModal
            stories={world.story_history ?? []}
            headlines={world.headlines ?? []}
            world={world}
            onClose={closeChronicles}
          />
        )}
        {showAchievements && <AchievementsModal world={world} onClose={closeAchievements} />}
        {showGoals && <GoalsModal world={world} onClose={closeGoals} />}
        {showFamilyTree && (
          <FamilyTreeModal
            organisms={world.organisms}
            currentTick={world.tick}
            sexWords={world.sex_words}
            focusId={familyTreeFocus}
            onClose={closeFamilyTree}
          />
        )}
        {showOrgSearch && (
          <OrgSearchModal
            organisms={world.organisms}
            onTrack={(id) => {
              followOrg(id)
              closeOrgSearch()
            }}
            onClose={closeOrgSearch}
            lineageNames={world.lineage_names}
          />
        )}
        {convoOrgId &&
          (() => {
            const org = world.organisms.find((o) => o.id === convoOrgId)
            return org ? (
              <ConversationsModal
                org={org}
                allOrgs={world.organisms}
                sexWords={world.sex_words}
                onClose={closeConvo}
              />
            ) : null
          })()}
        {lifeOrg && <LifeModal orgId={lifeOrg.id} orgName={lifeOrg.name} onClose={closeLife} />}
        {showStats && <StatsModal world={world} onClose={closeStats} onGuide={onGuide} />}
        {showAbout && <AboutModal onClose={closeAbout} />}
        {showNotable && <NotableOrgsModal organisms={world.organisms} onClose={closeNotable} />}
        {showDesktopSettings && <DesktopSettingsModal onClose={closeDesktopSettings} />}
      </Suspense>

      {showAllLineages && (
        <Suspense fallback={null}>
          <AllLineagesModal
            lineages={lineages}
            lineageWords={world.lineage_words}
            lineageNames={world.lineage_names}
            peril={world.tribes_in_peril}
            facts={lineageFacts(world)}
            fallen={fallenTribes(world)}
            onClose={closeAllLineages}
          />
        </Suspense>
      )}
    </>
  )
}
