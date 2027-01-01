import { expect, test } from '@playwright/test';

test.describe.configure({ timeout: 60_000 });

test('DocumentResults hides Reviewed and Prefer on quick decision rows and opens DecisionReview', async ({
	page
}) => {
	await page.goto('/?mock&idle&view=document&projectDecision');
	await page.waitForLoadState('networkidle');

	const main = page.getByRole('main');
	const results = main.getByRole('region', { name: 'Results', exact: true });

	// Quick decision task group omits Reviewed and Preferred columns and uses "View answers".
	const decisionGroup = results.locator('.task').filter({ hasText: 'Quick decision' });
	await expect(decisionGroup.locator('thead th')).toHaveText([
		'Job',
		'Model',
		'Read',
		'Cost',
		'View answers'
	]);
	await expect(decisionGroup.getByRole('button', { name: /Preferred|Make preferred/ })).toHaveCount(
		0
	);
	await expect(decisionGroup.getByRole('button', { name: 'Review', exact: true })).toHaveCount(0);

	// Text extraction still keeps its Reviewed and Preferred controls.
	const extractGroup = results.locator('.task').filter({ hasText: 'Extract text' });
	await expect(extractGroup.locator('thead th')).toContainText(['Reviewed']);
	await expect(extractGroup.getByRole('button', { name: 'Preferred', exact: true })).toHaveCount(1);

	// Opening View answers routes to DecisionReview instead of a blank text review.
	await decisionGroup.getByRole('button', { name: 'View answers', exact: true }).click();
	const answers = main.getByRole('region', { name: 'Quick decision answers' });
	await expect(answers).toBeVisible();
	await expect(main.getByRole('button', { name: 'Correct', exact: true })).toHaveCount(0);
	await expect(main.getByRole('button', { name: /Mark as reviewed/ })).toHaveCount(0);

	// Page 1 shows its own probabilities beside the whole-document summary.
	await expect(answers).toContainText('Answers for page 1');
	await expect(answers).toContainText('Is this page handwritten?');
	await expect(answers).toContainText('No');
	await expect(answers).toContainText('0.88');
	await expect(answers).toContainText('Whole document');
	await expect(answers).toContainText('1 page refused by the provider');

	// Clicking the page 2 link under Whole document jumps to page 2.
	await answers.getByRole('button', { name: 'Go to page 2' }).click();
	await expect(answers).toContainText('Answers for page 2');
	await expect(answers).toContainText('Yes');

	// Stepping to page 3 shows the provider refusal rather than an empty pane.
	await main.getByRole('button', { name: 'Next', exact: true }).click();
	await expect(answers).toContainText('Answers for page 3');
	await expect(answers).toContainText('Refused by the provider');

	// Keep and Set aside toggle directly on the linked project document.
	const keep = answers.getByRole('button', { name: 'Keep', exact: true });
	const aside = answers.getByRole('button', { name: 'Set aside', exact: true });
	await keep.click();
	await expect(keep).toHaveAttribute('aria-pressed', 'true');
	await expect(answers).toContainText('Kept (by hand)');
	await aside.click();
	await expect(aside).toHaveAttribute('aria-pressed', 'true');
	await expect(keep).toHaveAttribute('aria-pressed', 'false');
	await expect(answers).toContainText('Set aside (by hand)');

	// Sort and decide link opens the job straight on Sort and decide.
	await main.getByRole('button', { name: 'Sort and decide' }).click();
	await expect(main.getByRole('heading', { name: 'Sort and decide' })).toBeVisible();
});

test('DecisionReview renders text, audio, local video, YouTube and multi-setup comparisons', async ({
	page
}) => {
	const main = page.getByRole('main');

	// Text source
	await page.goto('/?mock&idle&view=review-decision-text');
	await expect(main.getByText('Brazzaville, le 14 mars 1932.')).toBeVisible();
	const answers = main.getByRole('region', { name: 'Quick decision answers' });
	await expect(answers).toContainText('Is this page handwritten?');
	await expect(answers).not.toContainText('Whole document');

	// Audio source: no misleading transcript timings message
	await page.goto('/?mock&idle&view=review-decision-audio');
	await expect(main.getByRole('button', { name: 'Play' })).toBeVisible();
	await expect(main.getByText('No word timings')).toHaveCount(0);
	await expect(answers).toContainText('0.72');

	// Local video source
	await page.goto('/?mock&idle&view=review-decision-video');
	await expect(answers).toContainText('0.62');
	await expect(main.getByText('No word timings')).toHaveCount(0);

	// YouTube source: poster shown without transcript click hint
	await page.goto('/?mock&idle&view=review-decision-youtube');
	await expect(main.getByText('Conférence Dakar 1958', { exact: true })).toBeVisible();
	await expect(main.getByText('No word timings')).toHaveCount(0);
	await expect(answers).toContainText('0.86');

	// Multi-setup comparison: both set-ups' answers shown with sigla
	await page.goto('/?mock&idle&view=review-decision&decisionCompare');
	await expect(answers.getByRole('heading', { level: 2, name: /gemini-decision-2/ })).toBeVisible();
	await expect(answers.getByRole('heading', { level: 2, name: /d1-2b/ })).toBeVisible();
	await expect(answers).toContainText('0.79');
});

test('French DocumentResults and DecisionReview use translated labels', async ({ page }) => {
	await page.goto('/?mock&idle&view=document&projectDecision&lang=fr');
	await page.waitForLoadState('networkidle');

	const main = page.getByRole('main');
	const results = main.getByRole('region', { name: 'Résultats', exact: true });
	const decisionGroup = results.locator('.task').filter({ hasText: 'Décision rapide' });
	await expect(decisionGroup.locator('thead th')).toHaveText([
		'Traitement',
		'Modèle',
		'Lu',
		'Coût',
		'Voir les réponses'
	]);

	await decisionGroup.getByRole('button', { name: 'Voir les réponses', exact: true }).click();
	const answers = main.getByRole('region', { name: 'Réponses de la décision rapide' });
	await expect(answers).toBeVisible();
	await expect(answers).toContainText('Document entier');
	await expect(answers.getByRole('button', { name: 'Garder', exact: true })).toBeVisible();
	await expect(answers.getByRole('button', { name: 'Écarter', exact: true })).toBeVisible();
	await expect(main.getByRole('button', { name: 'Trier et décider' })).toBeVisible();
	await expect(main.getByRole('button', { name: 'Tableau des réponses' })).toBeVisible();
});
