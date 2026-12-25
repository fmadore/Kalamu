// Settings › Ollama and other servers against the sample data (`?mock`, `src/lib/dev/mockServers.ts`): any
// address finds an Ollama with a model that reads pictures, one that reads only text and one run
// at ollama.com; a host with `nowhere` answers nothing, `locked` asks for a key and refuses
// `wrong`, `asleep` starts when it is asked and answers a minute later, `soma` has a model that says
// where its text sits. A server added is a provider like the others in New job, each model offered
// for what its trial showed.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { openView } from './helpers.js';

async function connect(main: Locator, name: string, address: string): Promise<void> {
	await main.getByRole('button', { name: 'Add a server' }).click();
	await main.getByRole('textbox', { name: 'Name' }).fill(name);
	await main.getByRole('textbox', { name: 'Address' }).fill(address);
	await main.getByRole('button', { name: 'Connect' }).click();
}

test('a server is added in three steps, and New job offers each model for what it did', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await expect(main.getByRole('tab', { name: 'Ollama and other servers' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
	await expect(main.getByText('No server added yet.')).toBeVisible();
	await expect(main.getByRole('link', { name: 'How to add a server' })).toHaveAttribute(
		'href',
		'https://kalamu.frederickmadore.com/guide/other-servers.html'
	);

	await connect(main, 'Lab Ollama', 'http://192.168.1.20:11434');
	await expect(main.getByText('Ollama 0.40.18, on the network at 192.168.1.20.')).toBeVisible();
	// Plain http to another computer: said before anything is sent.
	await expect(main.getByText(/your files travel over the network unencrypted/)).toBeVisible();
	// A model run at ollama.com cannot be ticked, and says why.
	await expect(main.getByRole('checkbox', { name: /gpt-oss:120b-cloud/ })).toBeDisabled();
	await expect(
		main.getByText('Runs at ollama.com, not on this server, so it cannot be added.')
	).toBeVisible();
	// What the server gives about each model, beside its name.
	await expect(
		main.getByText('8.1 GB · 12.2B parameters · Q4_K_M · reads images, the server says')
	).toBeVisible();
	// An embedding model is not set apart: it can be ticked, for the search by meaning only.
	await expect(main.getByRole('heading', { name: 'Not offered for work' })).toHaveCount(0);
	await expect(main.getByRole('checkbox', { name: /embeddinggemma/ })).toBeEnabled();
	await expect(
		main.getByText(
			/An embedding model: it turns texts into 768 numbers, the server says\. Tried for the search by meaning only\./
		)
	).toBeVisible();

	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	const gemma = main.getByRole('listitem').filter({ hasText: 'gemma3:12b' });
	const llama = main.getByRole('listitem').filter({ hasText: 'llama3.1:8b' });
	await expect(gemma.getByText(/^Trying…/)).toBeVisible();
	await expect(main.getByText('“Lab Ollama” is saved.', { exact: false })).toBeVisible();
	// The fields filled in give way to what was tried, and the models left unticked go.
	await expect(main.getByRole('textbox', { name: 'Name' })).toHaveCount(0);
	await expect(main.getByRole('textbox', { name: 'Address' })).toHaveCount(0);
	await expect(main.getByRole('checkbox', { name: /gpt-oss:120b-cloud/ })).toHaveCount(0);
	// Both results, each with what follows from it.
	await expect(gemma.getByText('offered for text extraction', { exact: true })).toBeVisible();
	await expect(
		gemma.getByText('With both, it is offered for tables of contents too.')
	).toBeVisible();
	await expect(llama.getByText('not offered for text extraction')).toBeVisible();
	await expect(
		llama.getByText('offered for analyses, corrections and translations', { exact: true })
	).toBeVisible();
	await main.getByRole('button', { name: 'Done' }).click();

	// Listed, with where it is and what each model is offered for.
	const listed = main
		.getByRole('listitem')
		.filter({ has: page.getByRole('heading', { name: 'Lab Ollama' }) });
	await expect(listed.getByText('On the network')).toBeVisible();
	await expect(listed.getByText('192.168.1.20:11434')).toBeVisible();
	await expect(
		listed.getByText(/^Offered for analyses, corrections and translations/)
	).toBeVisible();
	// Its key is not asked for among the providers' keys.
	await main.getByRole('tab', { name: 'API keys' }).click();
	await expect(main.getByText('Lab Ollama')).toHaveCount(0);

	// New job: the model that reads pages is offered for text extraction, under the servers'
	// heading with what serves it; the one that reads only text is not.
	await page
		.getByRole('navigation')
		.getByRole('button', { name: /^New job/ })
		.click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Tier', exact: true }).click();
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	const list = page.getByRole('listbox', { name: 'Model' });
	const servers = list.getByRole('group', { name: 'Other servers' });
	await expect(servers.getByRole('option', { name: /^gemma3:12b/ })).toContainText(
		'Ollama on the network at 192.168.1.20'
	);
	await expect(list.getByRole('option', { name: /^llama3\.1:8b/ })).toHaveCount(0);
	await servers.getByRole('option', { name: /^gemma3:12b/ }).click();
	await expect(setups.getByRole('combobox', { name: 'Model' }).first()).toHaveText(
		/gemma3:12b\s*Lab Ollama/
	);
	// No key to ask for, no price set, no economy mode.
	await expect(main.getByText(/No Lab Ollama key yet/)).toHaveCount(0);
	await expect(main.getByRole('heading', { name: 'Speed and price' })).toHaveCount(0);

	// An analysis: the model that reads only text is offered.
	await main.getByRole('button', { name: /^Analyse texts/ }).click();
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	await expect(list.getByRole('option', { name: /^llama3\.1:8b/ })).toBeVisible();
});

test('a server that starts only when it is asked is waited for, until Stop', async ({ page }) => {
	await page.clock.install();
	const main = await openView(page, 'settings-servers');
	const address = main.getByRole('textbox', { name: 'Address' });
	const slow = main.getByText(
		'Still no answer. A server that starts only when it is asked can take a few minutes.'
	);
	await connect(main, 'RunPod', 'https://asleep.example/openai/v1');
	await expect(main.getByRole('button', { name: 'Connecting…' })).toBeDisabled();
	await expect(slow).toHaveCount(0);
	await page.clock.runFor(10_000);
	await expect(slow).toBeVisible();
	// Stopped, nothing is said to be wrong, and what was typed can be changed or sent again.
	await main.getByRole('button', { name: 'Stop', exact: true }).click();
	await expect(slow).toHaveCount(0);
	await expect(main.getByRole('alert')).toHaveCount(0);
	await expect(address).toBeEnabled();
	await expect(address).toHaveValue('https://asleep.example/openai/v1');

	await main.getByRole('button', { name: 'Connect', exact: true }).click();
	await page.clock.runFor(62_000);
	await expect(main.getByText('Ollama 0.40.18, on the network at asleep.example.')).toBeVisible();
	await expect(slow).toHaveCount(0);

	// Saved, then asleep again: Try again waits for it too, and its Stop ends the wait.
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await page.clock.runFor(2_000);
	await main.getByRole('button', { name: 'Done' }).click();
	await page.clock.runFor(10 * 60_000);
	await main.getByRole('button', { name: 'Try gemma3:12b again' }).click();
	await page.clock.runFor(30_000);
	const trying = main.getByText(/^Trying…/);
	await expect(trying).toBeVisible();
	await main.getByRole('button', { name: 'Stop', exact: true }).click();
	await expect(trying).toHaveCount(0);
	await expect(main.getByText(/^Stopped/)).toBeVisible();
});

test('what kept a server from being found is said in plain words', async ({ page }) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Office', 'http://nowhere.lan:11434');
	const alert = main.getByRole('alert');
	await expect(alert).toContainText('Nothing answers at nowhere.lan:11434.');
	await expect(alert).toContainText('is running on that computer');
	await expect(alert).not.toContainText('internet');

	await main.getByRole('textbox', { name: 'Address' }).fill('http://locked.lan');
	await main.getByRole('button', { name: 'Connect' }).click();
	await expect(alert).toContainText('The server at locked.lan asks for a key.');
	await main.getByRole('checkbox', { name: 'This server asks for a key' }).check();
	// Ticked with the key left empty, Connect connects to nothing: the field says why (#388).
	const key = main.getByLabel(/^Key/);
	await main.getByRole('button', { name: 'Connect' }).click();
	await expect(key).toBeFocused();
	await expect(key).toHaveAttribute('aria-invalid', 'true');
	await expect(key).toHaveAccessibleDescription(
		'Type the key this server asks for, or untick “This server asks for a key”.'
	);
	await main.getByLabel(/^Key/).fill('wrong');
	await main.getByRole('button', { name: 'Connect' }).click();
	await expect(alert).toContainText('The server at locked.lan refused the key.');

	await main.getByRole('textbox', { name: 'Address' }).fill('localhost:11434');
	await main.getByRole('button', { name: 'Connect' }).click();
	await expect(alert).toHaveText('The address must start with http:// or https://.');
});

test('a slow trial can be stopped, and a server removed', async ({ page }) => {
	const main = await openView(page, 'settings-servers', '&trial-slow');
	await connect(main, 'Desk', 'http://localhost:11434');
	await expect(main.getByText('Ollama 0.40.18, on this computer.')).toBeVisible();
	await expect(main.getByText(/unencrypted/)).toHaveCount(0);
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Stop' }).click();
	await expect(main.getByText('Stopped, so it is not added.')).toBeVisible();
	await expect(main.getByText(/The server is not saved/)).toBeVisible();
	await main.getByRole('button', { name: 'Cancel' }).click();
	await expect(main.getByText('No server added yet.')).toBeVisible();

	// Added at last (the trial takes its time), then removed.
	await openView(page, 'settings-servers');
	await connect(main, 'Desk', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Done' }).click();
	const listed = main
		.getByRole('listitem')
		.filter({ has: page.getByRole('heading', { name: 'Desk' }) });
	await expect(listed.getByText('On this computer')).toBeVisible();
	page.once('dialog', (dialog) => {
		expect(dialog.message()).toContain('Its jobs and results stay.');
		void dialog.accept();
	});
	await listed.getByRole('button', { name: 'Remove' }).click();
	await expect(main.getByText('No server added yet.')).toBeVisible();
});

/** Adds the server `name` at `address` with gemma3:12b, which reads pages, from Settings. */
async function addServer(page: Page, main: Locator, name: string, address: string) {
	await connect(main, name, address);
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Done' }).click();
	await expect(main.getByRole('heading', { name })).toBeVisible();
}

/** Starts a text extraction with the server's model, agreeing to send it the files; the job's
 *  page opens, the job running (slowly, in the sample data). */
async function startOnServer(page: Page, main: Locator, name: string, host: string) {
	await page
		.getByRole('navigation')
		.getByRole('button', { name: /^New job/ })
		.click();
	await main.getByRole('button', { name: 'Add files' }).click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Tier', exact: true }).click();
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	await page
		.getByRole('listbox', { name: 'Model' })
		.getByRole('group', { name: 'Other servers' })
		.getByRole('option', { name: /^gemma3:12b/ })
		.click();
	page.once('dialog', (dialog) => {
		expect(dialog.message()).toContain(`the server “${name}” at ${host}`);
		void dialog.accept();
	});
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect(main.getByRole('button', { name: 'Pause' })).toBeVisible();
}

/** Settings › Ollama and other servers, reached from the sidebar so the sample data is kept. */
async function toServers(page: Page, main: Locator) {
	await page.getByRole('navigation').getByRole('button', { name: 'Settings' }).click();
	await main.getByRole('tab', { name: 'Ollama and other servers' }).click();
}

/** Changes the server's address in its form, its model tried again there. */
async function move(main: Locator, name: string, address: string) {
	const listed = main
		.getByRole('listitem')
		.filter({ has: main.page().getByRole('heading', { name }) });
	await listed.getByRole('button', { name: 'Edit' }).click();
	await main.getByRole('textbox', { name: 'Address' }).fill(address);
	await main.getByRole('button', { name: 'Connect' }).click();
	await main.getByRole('button', { name: 'Try and save' }).click();
}

test('a job resumed after its server moved asks again, naming the new host; declined, it waits', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await addServer(page, main, 'Lab Ollama', 'http://192.168.1.20:11434');
	await startOnServer(page, main, 'Lab Ollama', '192.168.1.20');
	await main.getByRole('button', { name: 'Pause' }).click();
	await expect(main.getByRole('button', { name: 'Resume' })).toBeVisible();
	const job = (await page.getByRole('heading', { level: 1 }).textContent())?.trim() ?? '';

	// Moved while the job waits: allowed, and its consent withdrawn.
	await toServers(page, main);
	await move(main, 'Lab Ollama', 'http://10.0.0.5:11434');
	await expect(main.getByText('“Lab Ollama” is saved.', { exact: false })).toBeVisible();
	await main.getByRole('button', { name: 'Done' }).click();

	// Resumed from the sidebar: asked again, about the new address; declined, nothing starts.
	const foot = page
		.getByRole('navigation', { name: 'Jobs' })
		.getByRole('region', { name: /^To resume/ });
	const resume = foot.getByRole('button', { name: `Resume “${job}”` });
	let asked = '';
	page.once('dialog', (dialog) => {
		asked = dialog.message();
		void dialog.dismiss();
	});
	await resume.click();
	await expect.poll(() => asked).toContain('the server “Lab Ollama” at 10.0.0.5');
	expect(asked).not.toContain('192.168.1.20');
	await expect(resume).toBeVisible();
	await expect(foot).toContainText('Paused');
	await expect(page.getByText(`“${job}” resumed.`)).toHaveCount(0);

	// Agreed to, it runs again.
	page.once('dialog', (dialog) => void dialog.accept());
	await resume.click();
	await expect(page.getByText(`“${job}” resumed.`)).toBeVisible();
});

test('a server a running job uses cannot be moved or removed until the job is paused', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await addServer(page, main, 'Lab Ollama', 'http://192.168.1.20:11434');
	await startOnServer(page, main, 'Lab Ollama', '192.168.1.20');
	const busy =
		'“Lab Ollama” is in use by a running job, or a preparation for the search by meaning. Pause it, or let it finish, then change or remove the server.';

	await toServers(page, main);
	const listed = main
		.getByRole('listitem')
		.filter({ has: page.getByRole('heading', { name: 'Lab Ollama' }) });
	page.once('dialog', (dialog) => {
		expect(dialog.message()).toContain('cannot be finished');
		void dialog.accept();
	});
	await listed.getByRole('button', { name: 'Remove' }).click();
	await expect(page.getByText(busy)).toBeVisible();
	await expect(main.getByRole('heading', { name: 'Lab Ollama' })).toBeVisible();

	await move(main, 'Lab Ollama', 'http://10.0.0.5:11434');
	await expect(main.getByRole('alert')).toHaveText(busy);
});

test('limits a save would refuse are said under the two fields, and Save goes to them', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Lab', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	const gemma = main.getByRole('listitem').filter({ hasText: 'gemma3:12b' });
	const more = gemma.getByText('More choices');
	await more.click();
	const context = gemma.getByRole('spinbutton', { name: /^Reads up to/ });
	const longest = gemma.getByRole('spinbutton', { name: /^Longest answer/ });
	await context.fill('400');
	const tooSmall =
		'This model must read more tokens than its longest answer: raise “Reads up to”, or lower “Longest answer”.';
	await expect(gemma.getByText(tooSmall)).toBeVisible();
	await expect(context).toHaveAttribute('aria-invalid', 'true');
	await expect(context).toHaveAccessibleDescription(tooSmall);
	// Closed again, then Try and add: nothing is tried, and the field at fault is shown.
	await more.click();
	await expect(context).toBeHidden();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(context).toBeFocused();
	await expect(gemma.getByText(/^Trying…/)).toHaveCount(0);
	await expect(main.getByText(/is saved/)).toHaveCount(0);

	// No room for an answer: said too, and Longest answer is the field shown.
	await context.fill('32768');
	await longest.fill('0');
	const noRoom = '“Longest answer” must be more than 0 tokens.';
	await expect(gemma.getByText(noRoom)).toBeVisible();
	await context.focus();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(longest).toBeFocused();
	await longest.fill('');
	await expect(gemma.getByText(noRoom)).toBeVisible();

	await longest.fill('8192');
	await expect(gemma.getByText(tooSmall)).toHaveCount(0);
	await expect(gemma.getByText(noRoom)).toHaveCount(0);
	await expect(context).toHaveAttribute('aria-invalid', 'false');
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(main.getByText('“Lab” is saved.', { exact: false })).toBeVisible();
});

test('a model is suggested a context and a picture size that fit, and a side out of bounds is said', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Lab', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	const gemma = main.getByRole('listitem').filter({ hasText: 'gemma3:12b' });
	await gemma.getByText('More choices').click();
	// Trained on 131,072 tokens, suggested 16,384, the trained maximum still said.
	await expect(gemma.getByRole('spinbutton', { name: /^Reads up to/ })).toHaveValue('16384');
	await expect(gemma.getByRole('spinbutton', { name: /^Longest answer/ })).toHaveValue('4096');
	await expect(
		gemma.getByText(
			'Trained to read up to 131,072 tokens. In tokens, the answer included. More takes more of the server’s memory.'
		)
	).toBeVisible();
	const side = gemma.getByRole('spinbutton', { name: /^Largest side of a picture/ });
	await expect(side).toHaveValue('2048');
	await side.fill('100');
	await expect(side).toHaveAttribute('aria-invalid', 'true');
	await expect(gemma.getByText('From 512 to 7,680 pixels.')).toBeVisible();
	// Closed again, then Try and add: nothing is tried, and the field is shown.
	await gemma.getByText('More choices').click();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(side).toBeFocused();
	await expect(gemma.getByText(/^Trying…/)).toHaveCount(0);
	await side.fill('1600');
	await expect(side).toHaveAttribute('aria-invalid', 'false');
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(main.getByText('“Lab” is saved.', { exact: false })).toBeVisible();
});

test('a model changed on the server since its trial is said so, and tried again', async ({
	page
}) => {
	// The sample server gives another digest for each model once it is added.
	const main = await openView(page, 'settings-servers', '&model-changed');
	await connect(main, 'Lab', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Done' }).click();

	const listed = main
		.getByRole('listitem')
		.filter({ has: page.getByRole('heading', { name: 'Lab' }) });
	const inList = (model: string) => listed.getByRole('listitem').filter({ hasText: model });
	const changed =
		/^Changed on the server since it was tried on .+: the model under this name is not the one tried\. Choose “Try again” before using it\.$/;
	await expect(inList('gemma3:12b').getByText(changed)).toBeVisible();
	await expect(inList('llama3.1:8b').getByText(changed)).toBeVisible();

	await inList('gemma3:12b').getByRole('button', { name: 'Try gemma3:12b again' }).click();
	await expect(
		inList('gemma3:12b').getByText(
			'The model under this name had changed on the server since its last trial: this trial is of the model there now.'
		)
	).toBeVisible();
	await expect(inList('gemma3:12b').getByText(changed)).toHaveCount(0);

	// In the form: the model not tried again is tried on Try and save, the other kept.
	await listed.getByRole('button', { name: 'Edit' }).click();
	await main.getByRole('button', { name: 'Connect' }).click();
	const form = main.getByRole('region', { name: 'Change “Lab”' });
	const inForm = (model: string) => form.getByRole('listitem').filter({ hasText: model });
	await expect(
		inForm('llama3.1:8b').getByText(
			/^Changed on the server since its trial on .+, so “Try and save” tries it again\.$/
		)
	).toBeVisible();
	await expect(inForm('gemma3:12b').getByText(/^Changed on the server/)).toHaveCount(0);
	await form.getByRole('button', { name: 'Try and save' }).click();
	await expect(inForm('gemma3:12b').getByText(/at this address: kept as it was/)).toBeVisible();
	await expect(main.getByText('“Lab” is saved.', { exact: false })).toBeVisible();
});

test('opening the list asks the servers near by what they hold, and wakes none on the internet', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await addServer(page, main, 'Lab Ollama', 'http://192.168.1.20:11434');
	await addServer(page, main, 'Rented Ollama', 'https://ollama.example');
	const asked = () => page.evaluate(() => window.__kalamuServersAsked ?? []);
	const before = (await asked()).length;
	await main.getByRole('tab', { name: 'General' }).click();
	await main.getByRole('tab', { name: 'Ollama and other servers' }).click();
	await expect(main.getByRole('heading', { name: 'Rented Ollama' })).toBeVisible();
	await expect.poll(async () => (await asked()).slice(before)).toEqual(['192.168.1.20:11434']);
	expect(await asked()).not.toContain('ollama.example');
});

test('a model on this computer given no price has nothing to pay, one on the network is not priced', async ({
	page
}) => {
	// #412: the engine prices a server on this computer given no price at nothing, and New job
	// says so; one on the network stays not priced.
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Desk', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Done' }).click();
	await connect(main, 'Lab', 'http://192.168.1.20:11434');
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Done' }).click();

	await page
		.getByRole('navigation')
		.getByRole('button', { name: /^New job/ })
		.click();
	await main.getByRole('button', { name: 'Add files' }).click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Tier', exact: true }).click();
	const estimate = page.getByRole('complementary').filter({ hasText: 'Estimated cost' });
	const pick = async (server: RegExp) => {
		await setups.getByRole('combobox', { name: 'Model' }).first().click();
		await page
			.getByRole('listbox', { name: 'Model' })
			.getByRole('group', { name: 'Other servers' })
			.getByRole('option', { name: /^gemma3:12b/ })
			.filter({ hasText: server })
			.click();
	};

	await pick(/on this computer/);
	await expect(estimate).toContainText('nothing to pay, on this computer');
	await pick(/192\.168\.1\.20/);
	await expect(estimate).toContainText('not priced');
	await expect(estimate).not.toContainText('nothing to pay');
});

test('a model Try again leaves out is said why, on screen', async ({ page }) => {
	// #372: the sample server's models, tried again, now neither read nor fill.
	const main = await openView(page, 'settings-servers', '&trial-neither');
	await connect(main, 'Lab', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await main.getByRole('button', { name: 'Done' }).click();

	const listed = main
		.getByRole('listitem')
		.filter({ has: page.getByRole('heading', { name: 'Lab' }) });
	await listed.getByRole('button', { name: 'Try gemma3:12b again' }).click();
	await expect(
		listed.getByText(
			'gemma3:12b was taken off this server’s list after trying it again. What the trial found:'
		)
	).toBeVisible();
	await expect(listed.getByText('Its server says this model reads no pictures.')).toBeVisible();
	await expect(
		listed.getByText('It did not fill the form right; it answered: “Bamako, 1957”')
	).toBeVisible();
	await expect(listed.getByRole('button', { name: 'Try gemma3:12b again' })).toHaveCount(0);
	await expect(listed.getByRole('button', { name: 'Try llama3.1:8b again' })).toBeVisible();
});

test('a job on a model changed since its trial offers the trial first, and may start anyway', async ({
	page
}) => {
	// #372: the sample server gives another digest for each model once it is added.
	const main = await openView(page, 'settings-servers', '&model-changed');
	await addServer(page, main, 'Lab Ollama', 'http://192.168.1.20:11434');
	const newJob = async () => {
		await page
			.getByRole('navigation')
			.getByRole('button', { name: /^New job/ })
			.click();
		await main.getByRole('button', { name: 'Add files' }).click();
		const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
		await setups.getByRole('button', { name: 'Tier', exact: true }).click();
		await setups.getByRole('combobox', { name: 'Model' }).first().click();
		await page
			.getByRole('listbox', { name: 'Model' })
			.getByRole('group', { name: 'Other servers' })
			.getByRole('option', { name: /^gemma3:12b/ })
			.click();
	};
	const changed =
		/^“gemma3:12b” on “Lab Ollama” changed on the server since its trial: the model under this name is not the one tried/;

	// Tried first: Settings › Ollama and other servers opens, and nothing starts.
	await newJob();
	let asked: string[] = [];
	page.once('dialog', (dialog) => {
		asked.push(dialog.message());
		void dialog.dismiss();
	});
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect(main.getByRole('tab', { name: 'Ollama and other servers' })).toHaveAttribute(
		'aria-selected',
		'true'
	);
	expect(asked).toHaveLength(1);
	expect(asked[0]).toMatch(changed);

	// Started anyway: then asked, as always, to send the files to the server.
	await newJob();
	asked = [];
	page.on('dialog', (dialog) => {
		asked.push(dialog.message());
		void dialog.accept();
	});
	await page.getByRole('button', { name: /^Start(?! over)/ }).click();
	await expect(main.getByRole('button', { name: 'Pause' })).toBeVisible();
	expect(asked).toHaveLength(2);
	expect(asked[0]).toMatch(changed);
	expect(asked[1]).toContain('the server “Lab Ollama” at 192.168.1.20');
});

test('an embedding model is tried for the search by meaning alone, and saved on its own', async ({
	page
}) => {
	// #373: one vector earns it the search by meaning, its trial saying for what and for what not.
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Lab', 'http://192.168.1.20:11434');
	await main.getByRole('checkbox', { name: /embeddinggemma/ }).check();
	const embedding = main.getByRole('listitem').filter({ hasText: 'embeddinggemma' });
	await embedding.getByText('More choices').click();
	// Its longest passage alone: it writes no answer and reads no picture.
	await expect(embedding.getByRole('spinbutton', { name: /^Reads up to/ })).toHaveValue('2048');
	await expect(embedding.getByRole('spinbutton', { name: /^Longest answer/ })).toHaveCount(0);
	await expect(
		embedding.getByRole('spinbutton', { name: /^Largest side of a picture/ })
	).toHaveCount(0);
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(main.getByText('“Lab” is saved.', { exact: false })).toBeVisible();
	await expect(embedding.getByText('For the search by meaning', { exact: true })).toBeVisible();
	await expect(
		embedding.getByText(
			'turned the trial’s text into 768 numbers: offered for the search by meaning, the documents’ neighbours and their map, and for nothing else'
		)
	).toBeVisible();
	await expect(embedding.getByText('Reads pages')).toHaveCount(0);
});

test('what is ticked and chosen stays when the box says the address leads to another computer', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Mac mini', 'http://localhost:11435');
	await expect(main.getByText('Ollama 0.40.18, on this computer.')).toBeVisible();
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	const gemma = main.getByRole('listitem').filter({ hasText: 'gemma3:12b' });
	await gemma.getByText('More choices').click();
	await gemma.getByRole('spinbutton', { name: /^Reads up to/ }).fill('16384');

	await main
		.getByRole('checkbox', {
			name: 'This address leads to another computer (for example an SSH tunnel)'
		})
		.check();
	await expect(main.getByText('Ollama 0.40.18, on another computer.')).toBeVisible();
	await expect(main.getByRole('checkbox', { name: /gemma3:12b/ })).toBeChecked();
	await expect(main.getByRole('checkbox', { name: /llama3\.1:8b/ })).toBeChecked();
	await expect(main.getByRole('checkbox', { name: /embeddinggemma/ })).not.toBeChecked();
	// Its *More choices* stay open, as the researcher left them, with the limit typed.
	await expect(gemma.getByRole('spinbutton', { name: /^Reads up to/ })).toHaveValue('16384');

	// The address typed again hides what was found; connected again, the ticks are still there.
	const address = main.getByRole('textbox', { name: 'Address' });
	await address.fill('http://localhost:1143');
	await expect(main.getByRole('checkbox', { name: /gemma3:12b/ })).toHaveCount(0);
	await address.fill('http://localhost:11435');
	await main.getByRole('button', { name: 'Connect' }).click();
	await expect(main.getByRole('checkbox', { name: /gemma3:12b/ })).toBeChecked();
	await expect(main.getByRole('checkbox', { name: /llama3\.1:8b/ })).toBeChecked();
});

/** A model made to read pages, which says where the text of each block sits (#84): its trial says
 *  so in a line of its own, and New job offers it the files that need places, with no prompt to
 *  choose. */
test('a model that says where its text sits writes ALTO, PAGE XML and a searchable PDF', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Rented', 'http://soma.lan:8000/v1');
	await main.getByRole('checkbox', { name: /soma-1x-lite/ }).check();
	await main.getByRole('checkbox', { name: /gemma3:12b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	const tried = (model: string) => main.getByRole('listitem').filter({ hasText: model });
	const places = 'its pages can also be saved as ALTO XML, PAGE XML and a searchable PDF';
	await expect(tried('soma-1x-lite').getByText('Says where its text sits')).toBeVisible();
	await expect(tried('soma-1x-lite').getByText(places)).toBeVisible();
	// The others are said nothing more than before.
	await expect(tried('gemma3:12b').getByText('Reads pages')).toBeVisible();
	await expect(tried('gemma3:12b').getByText('Says where its text sits')).toHaveCount(0);
	await main.getByRole('button', { name: 'Done' }).click();

	await page
		.getByRole('navigation')
		.getByRole('button', { name: /^New job/ })
		.click();
	await main.getByRole('button', { name: 'Add files' }).click();
	const setups = main.getByRole('region', { name: /^Which model should do the work\?/ });
	await setups.getByRole('button', { name: 'Tier', exact: true }).click();
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	const alto = main
		.getByRole('group', { name: /^Formats/ })
		.getByRole('checkbox', { name: /^ALTO XML/ });
	const list = page.getByRole('listbox', { name: 'Model' });
	await list.getByRole('option', { name: /^gemma3:12b/ }).click();
	await expect(alto).toHaveCount(0);
	await setups.getByRole('combobox', { name: 'Model' }).first().click();
	await list.getByRole('option', { name: /^soma-1x-lite/ }).click();
	await expect(alto).toBeVisible();
	await expect(
		main.getByRole('region', { name: /^Which prompt should the model follow\?/ })
	).toContainText('soma-1x-lite:Q8_0 takes no prompt');
});

test('every model that may be ticked is selected at once, and unselected again', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Lab', 'http://192.168.1.20:11434');
	const all = main.getByRole('checkbox', { name: 'Select all the models' });
	const gemma = main.getByRole('checkbox', { name: /gemma3:12b/ });
	await expect(all).not.toBeChecked();
	await gemma.check();
	await all.check();
	for (const name of [/gemma3:12b/, /llama3\.1:8b/, /Qwen2\.5-VL/, /embeddinggemma/])
		await expect(main.getByRole('checkbox', { name })).toBeChecked();
	// A model run at ollama.com is never ticked.
	await expect(main.getByRole('checkbox', { name: /gpt-oss:120b-cloud/ })).not.toBeChecked();
	await expect(all).toBeChecked();
	await all.uncheck();
	await expect(gemma).not.toBeChecked();
	await expect(main.getByRole('checkbox', { name: /embeddinggemma/ })).not.toBeChecked();
});

test('a name another server has is refused at the name field, before any trial', async ({
	page
}) => {
	const main = await openView(page, 'settings-servers');
	await connect(main, 'Lab', 'http://192.168.1.20:11434');
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(main.getByText('“Lab” is saved.', { exact: false })).toBeVisible();
	await main.getByRole('button', { name: 'Done' }).click();

	await connect(main, ' lab ', 'http://localhost:11434');
	await main.getByRole('checkbox', { name: /llama3\.1:8b/ }).check();
	await main.getByRole('button', { name: 'Try and add' }).click();
	const name = main.getByRole('textbox', { name: 'Name' });
	const taken = 'A server is already called “lab”. Choose another name.';
	await expect(name).toBeFocused();
	await expect(name).toHaveAttribute('aria-invalid', 'true');
	await expect(name).toHaveAccessibleDescription(taken);
	await expect(main.getByText(/^Trying…/)).toHaveCount(0);
	// Another name, and it is added.
	await name.fill('Desk');
	await expect(name).not.toHaveAttribute('aria-invalid');
	await main.getByRole('button', { name: 'Try and add' }).click();
	await expect(main.getByText('“Desk” is saved.', { exact: false })).toBeVisible();
});
