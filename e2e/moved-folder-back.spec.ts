// The way back from a moved data folder (issue #382): choosing the place the data was moved from
// while the old folder is still there is refused with how to come back, not as any folder that
// holds files. What is refused is Rust's, tested in `crates/storage`.

import { expect, test } from '@playwright/test';

test('the folder the data was moved from is refused with the way back', async ({ page }) => {
	await page.goto('/?mock&view=settings-general&storage=back');
	await page.waitForLoadState('networkidle');
	const main = page.getByRole('main');
	await main.getByRole('button', { name: 'Move…' }).click();
	const said = page.getByText('is where Kalamu’s data was before it was moved');
	await expect(said).toBeVisible();
	await expect(said).toContainText('rename that folder or move it elsewhere');
	await expect(said).toContainText('then choose this place again');
	await expect(page.getByText('already holds files')).toHaveCount(0);
});
